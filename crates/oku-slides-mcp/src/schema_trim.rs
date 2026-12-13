//! Lighter input schemas: every tool's schema goes with each model call, so what a model
//! reads without loss is cut here (t-1996).
//!
//! - `format` (`double`, `uint`…) and a `null` `default` carry nothing the type and the
//!   description do not;
//! - `base` and `overlay` of `NewTable` are host-only: the agent never writes them (they stay in
//!   the type's own schema, for the other consumers);
//! - a leaf `$defs` entry (one with no `$ref`) used once, or small, is written where it is used.
//!
//! Run on the schema as generated, before [`crate::tools::nest_schema`] moves the `$defs`.

use serde_json::{Map, Value};

/// Prefix of the `$ref`s of a freshly generated schema.
const DEFS_REF: &str = "#/$defs/";

/// A leaf definition at most this long (compact JSON, bytes) is inlined even when used often.
const SMALL_DEF: usize = 100;

/// Keywords whose value is data (a literal), not a schema: never read as one.
const LITERALS: [&str; 4] = ["default", "const", "enum", "examples"];

/// The definition holding the table of `add_data`, and its fields only the host writes.
const TABLE_DEF: &str = "NewTable";
const HOST_ONLY: [&str; 2] = ["base", "overlay"];

/// Trims `schema` in place; see the module doc.
pub(crate) fn trim(schema: &mut Value) {
    drop_host_only(schema);
    trim_keywords(schema);
    inline_defs(schema);
}

/// Removes the host-only fields of the table, then the definitions nothing refers to any more.
fn drop_host_only(schema: &mut Value) {
    let Some(props) = schema.pointer_mut(&format!("/$defs/{TABLE_DEF}/properties")).and_then(Value::as_object_mut)
    else {
        return;
    };
    for field in HOST_ONLY {
        props.remove(field);
    }
    loop {
        let mut counts = Map::new();
        count_refs(schema, &mut counts);
        let Some(defs) = schema.get_mut("$defs").and_then(Value::as_object_mut) else { return };
        let before = defs.len();
        defs.retain(|name, _| counts.contains_key(name));
        if defs.len() == before {
            return;
        }
    }
}

/// Visits the schemas under `map`, skipping the keywords that hold literals.
fn schema_children(map: &Map<String, Value>) -> impl Iterator<Item = &Value> {
    map.iter().filter(|(k, _)| !LITERALS.contains(&k.as_str())).map(|(_, v)| v)
}

/// Drops `format` and a `null` `default` in every schema.
fn trim_keywords(node: &mut Value) {
    match node {
        Value::Object(map) => {
            for (key, child) in map.iter_mut() {
                if LITERALS.contains(&key.as_str()) {
                    // A literal payload: a `format` key in an example is data.
                } else if matches!(key.as_str(), "properties" | "$defs") {
                    // A map of name -> schema: a property called `format` is not a keyword.
                    if let Value::Object(named) = child {
                        named.values_mut().for_each(trim_keywords);
                    }
                } else {
                    trim_keywords(child);
                }
            }
            if map.get("format").is_some_and(Value::is_string) {
                map.remove("format");
            }
            if map.get("default").is_some_and(Value::is_null) {
                map.remove("default");
            }
        }
        Value::Array(items) => items.iter_mut().for_each(trim_keywords),
        _ => {}
    }
}

/// The name a `$ref` node points to in the root `$defs`, if it does.
fn ref_name(node: &Map<String, Value>) -> Option<&str> {
    node.get("$ref")?.as_str()?.strip_prefix(DEFS_REF)
}

/// How many times each definition is referenced, in the schema and in the other definitions.
fn count_refs(node: &Value, counts: &mut Map<String, Value>) {
    match node {
        Value::Object(map) => {
            if let Some(name) = ref_name(map) {
                let n = counts.get(name).and_then(Value::as_u64).unwrap_or(0);
                counts.insert(name.to_owned(), Value::from(n + 1));
            }
            schema_children(map).for_each(|v| count_refs(v, counts));
        }
        Value::Array(items) => items.iter().for_each(|v| count_refs(v, counts)),
        _ => {}
    }
}

/// Whether `node` holds a `$ref` anywhere.
fn has_ref(node: &Value) -> bool {
    match node {
        Value::Object(map) => map.contains_key("$ref") || schema_children(map).any(has_ref),
        Value::Array(items) => items.iter().any(has_ref),
        _ => false,
    }
}

/// Replaces each `$ref` to a name in `inlined` by its definition; the node's own keywords
/// (a `description` next to the `$ref`) win over the definition's.
fn substitute(node: &mut Value, inlined: &Map<String, Value>) {
    match node {
        Value::Object(map) => {
            map.iter_mut().filter(|(k, _)| !LITERALS.contains(&k.as_str())).for_each(|(_, v)| substitute(v, inlined));
            let def = ref_name(map).and_then(|n| inlined.get(n)).and_then(Value::as_object);
            if let Some(def) = def {
                map.remove("$ref");
                for (k, v) in def {
                    map.entry(k.clone()).or_insert_with(|| v.clone());
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|v| substitute(v, inlined)),
        _ => {}
    }
}

/// Inlines the leaf definitions used once or small, repeating while a definition becomes a leaf.
fn inline_defs(schema: &mut Value) {
    loop {
        let Some(defs) = schema.get("$defs").and_then(Value::as_object) else { return };
        let mut counts = Map::new();
        count_refs(schema, &mut counts);
        let inlined: Map<String, Value> = defs
            .iter()
            .filter(|(name, def)| {
                let used = counts.get(*name).and_then(Value::as_u64).unwrap_or(0);
                !has_ref(def) && (used <= 1 || def.to_string().len() <= SMALL_DEF)
            })
            .map(|(name, def)| (name.clone(), def.clone()))
            .collect();
        if inlined.is_empty() {
            return;
        }
        substitute(schema, &inlined);
        if let Some(defs) = schema.get_mut("$defs").and_then(Value::as_object_mut) {
            defs.retain(|name, _| !inlined.contains_key(name));
        }
        if schema.get("$defs").and_then(Value::as_object).is_some_and(Map::is_empty)
            && let Some(root) = schema.as_object_mut()
        {
            root.remove("$defs");
        }
    }
}

#[cfg(test)]
#[path = "schema_trim_tests.rs"]
mod schema_trim_tests;
