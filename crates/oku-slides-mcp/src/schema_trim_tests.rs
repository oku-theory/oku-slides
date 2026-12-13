use serde_json::{Value, json};
use speculoos::prelude::*;

use super::trim;

#[test]
fn drops_format_and_null_default_but_not_a_property_with_that_name() {
    let mut schema = json!({
        "type": "object",
        "properties": {
            "format": { "type": "string", "default": null },
            "w": { "type": "number", "format": "double", "default": 3 },
        }
    });
    trim(&mut schema);
    assert_that!(schema).is_equal_to(json!({
        "type": "object",
        "properties": { "format": { "type": "string" }, "w": { "type": "number", "default": 3 } }
    }));
}

/// Strict client dialects want the `type` next to a `const`.
#[test]
fn a_const_keeps_its_type() {
    let mut schema = json!({ "properties": { "op": { "type": "string", "const": "set_param" } } });
    trim(&mut schema);
    assert_that!(schema["properties"]["op"]).is_equal_to(json!({ "type": "string", "const": "set_param" }));
}

#[test]
fn literal_payloads_are_data_not_schemas() {
    let literal = json!({ "format": "x", "default": null, "$ref": "#/$defs/Small" });
    let mut schema = json!({
        "properties": { "a": { "type": "object", "default": literal.clone(), "examples": [literal.clone()] } },
        "$defs": { "Small": { "type": "string" } }
    });
    trim(&mut schema);
    assert_that!(schema["properties"]["a"]["default"]).is_equal_to(literal.clone());
    assert_that!(schema["properties"]["a"]["examples"]).is_equal_to(json!([literal]));
}

#[test]
fn the_tables_host_only_fields_and_their_definitions_are_dropped() {
    let mut schema = json!({
        "properties": { "t": { "$ref": "#/$defs/NewTable" } },
        "$defs": {
            "NewTable": { "type": "object", "properties": {
                "rows": { "type": "array" },
                "base": { "$ref": "#/$defs/BaseRef" },
                "overlay": { "type": "object" } } },
            "BaseRef": { "properties": { "cols": { "$ref": "#/$defs/BaseColumn" } } },
            "BaseColumn": { "type": "string", "description": "big" }
        }
    });
    trim(&mut schema);
    assert_that!(
        schema["properties"]["t"]["properties"].as_object().unwrap().keys().map(String::as_str).collect::<Vec<_>>()
    )
    .is_equal_to(vec!["rows"]);
    assert_that!(schema.get("$defs").is_none()).is_true();
}

#[test]
fn inlines_leaf_defs_used_once_or_small_and_keeps_the_others() {
    let big = "x".repeat(200);
    let mut schema = json!({
        "properties": {
            "a": { "description": "mine", "$ref": "#/$defs/Once" },
            "b": { "$ref": "#/$defs/Small" },
            "c": { "$ref": "#/$defs/Small" },
            "d": { "$ref": "#/$defs/Big" },
            "e": { "$ref": "#/$defs/Big" },
            "f": { "$ref": "#/$defs/Tree" },
        },
        "$defs": {
            "Once": { "description": "theirs", "type": "string", "minLength": 1 },
            "Small": { "type": "string" },
            "Big": { "description": big },
            "Tree": { "properties": { "next": { "$ref": "#/$defs/Tree" } } },
        }
    });
    trim(&mut schema);
    assert_that!(schema["properties"]["a"])
        .is_equal_to(json!({ "description": "mine", "type": "string", "minLength": 1 }));
    assert_that!(schema["properties"]["b"]).is_equal_to(json!({ "type": "string" }));
    let kept: Vec<&str> = schema["$defs"].as_object().unwrap().keys().map(String::as_str).collect();
    assert_that!(kept).is_equal_to(vec!["Big", "Tree"]);
    assert_that!(schema["properties"]["d"]["$ref"].as_str()).is_equal_to(Some("#/$defs/Big"));
}

#[test]
fn a_def_that_becomes_a_leaf_is_inlined_in_turn() {
    let mut schema = json!({
        "properties": { "a": { "$ref": "#/$defs/Outer" } },
        "$defs": { "Outer": { "properties": { "i": { "$ref": "#/$defs/Inner" } } }, "Inner": { "type": "integer" } }
    });
    trim(&mut schema);
    assert_that!(schema.get("$defs")).is_none();
    assert_that!(schema["properties"]["a"]["properties"]["i"]).is_equal_to(json!({ "type": "integer" }));
    assert_that!(Value::to_string(&schema).contains("$ref")).is_false();
}
