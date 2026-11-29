//! Réconciliation : amène les conteneurs Loro à l'état d'un `Deck` JSON, par diff.

use std::collections::{HashMap, HashSet};

use loro::{Container, LoroMap, LoroMovableList, LoroText, LoroValue, UpdateOptions, ValueOrContainer};
use serde_json::{Map, Value};
use snafu::ResultExt;

use super::schema::{Ctx, Kind, LIST, RICH, SLIDES, column_kind, columns, declared, param_kind};
use super::tree::{deck_tree_at, elements, lis, tree_at, wanted_slides};
use crate::error::{ContainerOutsideParamsSnafu, LoroSnafu, ReplicaInner, SlidesInParamsSnafu};
use crate::ops::Moved;
use crate::widget::{ParamSchema, WidgetRegistry};

pub(super) type Res = Result<(), ReplicaInner>;

pub(super) fn json_to_loro(v: &Value) -> LoroValue {
    match v {
        Value::Null => LoroValue::Null,
        Value::Bool(b) => LoroValue::Bool(*b),
        Value::Number(n) => match n.as_i64() {
            Some(i) => LoroValue::I64(i),
            None => LoroValue::Double(n.as_f64().unwrap_or_default()),
        },
        Value::String(s) => LoroValue::from(s.as_str()),
        Value::Array(a) => LoroValue::from(a.iter().map(json_to_loro).collect::<Vec<_>>()),
        Value::Object(o) => {
            LoroValue::from(o.iter().map(|(k, v)| (k.clone(), json_to_loro(v))).collect::<HashMap<_, _>>())
        }
    }
}

pub(super) fn text_at(map: &LoroMap, key: &str) -> Result<LoroText, ReplicaInner> {
    match map.get(key) {
        Some(ValueOrContainer::Container(Container::Text(t))) => Ok(t),
        _ => map.insert_container(key, LoroText::new()).context(LoroSnafu),
    }
}

pub(super) fn list_at(map: &LoroMap, key: &str) -> Result<LoroMovableList, ReplicaInner> {
    match map.get(key) {
        Some(ValueOrContainer::Container(Container::MovableList(l))) => Ok(l),
        _ => map.insert_container(key, LoroMovableList::new()).context(LoroSnafu),
    }
}

pub(super) fn map_at(map: &LoroMap, key: &str) -> Result<LoroMap, ReplicaInner> {
    match map.get(key) {
        Some(ValueOrContainer::Container(Container::Map(m))) => Ok(m),
        _ => map.insert_container(key, LoroMap::new()).context(LoroSnafu),
    }
}

pub(super) fn set_value(map: &LoroMap, key: &str, v: LoroValue) -> Res {
    if matches!(map.get(key), Some(ValueOrContainer::Value(old)) if old == v) {
        return Ok(());
    }
    map.insert(key, v).context(LoroSnafu)
}

/// Longest text, in chars, still diffed per character; a longer one is diffed per line.
///
/// Loro's Myers diff costs O((N + M) · D) time and allocates O(N + M) per side: a 1 MiB
/// knowledge file rewritten whole would block the apply.
pub(super) const CHAR_DIFF_MAX_CHARS: usize = 64 * 1024;

/// Time budget of each Loro text diff, in milliseconds, in production.
pub(super) const DIFF_TIMEOUT_MS: f64 = 100.0;

/// Brings `t` to `s`, with diffs bounded by `budget_ms` each.
///
/// Per character up to [`CHAR_DIFF_MAX_CHARS`], else per line; a diff past `budget_ms`
/// steps down to the per-line diff, then to replacing the whole text. Each step down is a
/// deliberate loss of merge granularity (a concurrent edit to the replaced span may be
/// lost), never of content: the text always ends equal to `s`. A timed-out diff may have
/// applied part of its edits (Loro 1.17.1 `diff_impl::conquer` streams the edits of the
/// first half before timing out on the second); the next step starts from there.
pub(super) fn sync_text(t: &LoroText, s: &str, budget_ms: f64) -> Res {
    let old = t.to_string();
    if old == s {
        return Ok(());
    }
    let bounded = || UpdateOptions { timeout_ms: Some(budget_ms), use_refined_diff: true };
    let small = old.chars().count().max(s.chars().count()) <= CHAR_DIFF_MAX_CHARS;
    if small && t.update(s, bounded()).is_ok() {
        return Ok(());
    }
    if t.update_by_line(s, bounded()).is_ok() {
        return Ok(());
    }
    tracing::debug!(bytes = s.len(), "text diff past its time budget: whole text replaced");
    t.splice(0, t.len_unicode(), s).context(LoroSnafu)?;
    Ok(())
}

/// Commits pending changes; called before nodes are born marked (t-776).
pub(super) type Split<'a> = &'a dyn Fn();

/// La carte `{rich: LoroText}` d'un paramètre `rich` : réutilisée si elle
/// ne porte rien d'autre, remplacée sinon.
fn rich_at(map: &LoroMap, key: &str) -> Result<LoroText, ReplicaInner> {
    let m = match map.get(key) {
        Some(ValueOrContainer::Container(Container::Map(m))) if m.keys().all(|k| &*k == RICH) => m,
        _ => map.insert_container(key, LoroMap::new()).context(LoroSnafu)?,
    };
    text_at(&m, RICH)
}

/// La liste des items de la carte `{list: LoroMovableList}` d'un paramètre
/// `list` : réutilisée si elle ne porte rien d'autre, remplacée sinon.
fn items_at(map: &LoroMap, key: &str) -> Result<LoroMovableList, ReplicaInner> {
    let m = match map.get(key) {
        Some(ValueOrContainer::Container(Container::Map(m))) if m.keys().all(|k| &*k == LIST) => m,
        _ => map.insert_container(key, LoroMap::new()).context(LoroSnafu)?,
    };
    list_at(&m, LIST)
}

/// Vide le conteneur `entry` de `map[key]` ; une valeur, ou une carte
/// ordinaire, est retirée.
fn empty_or_delete(map: &LoroMap, key: &str, entry: ValueOrContainer, budget_ms: f64) -> Res {
    match entry {
        ValueOrContainer::Container(Container::Text(t)) => sync_text(&t, "", budget_ms),
        ValueOrContainer::Container(Container::Map(m)) if m.len() == 1 && m.get(RICH).is_some() => {
            super::rich::sync(&text_at(&m, RICH)?, &Value::Array(Vec::new()), budget_ms)
        }
        ValueOrContainer::Container(Container::Map(m)) if m.len() == 1 && m.get(LIST).is_some() => {
            clear(&list_at(&m, LIST)?)
        }
        _ => map.delete(key).context(LoroSnafu),
    }
}

fn clear(l: &LoroMovableList) -> Res {
    if !l.is_empty() {
        l.delete(0, l.len()).context(LoroSnafu)?;
    }
    Ok(())
}

/// Réconciliation d'un deck : le registre donne le type des paramètres.
pub(super) struct Writer<'a> {
    pub(super) registry: &'a WidgetRegistry,
    pub(super) split: Split<'a>,
    /// Clé de la marque de suppression de ce pair (`mark_key`).
    pub(super) mark_key: String,
    /// Les déplacements entre slides annoncés par `move_element` (R5, point 3).
    pub(super) moves: &'a [Moved],
    /// Commit silencieux où les nœuds créés naissent marqués (t-776) ; `None` : création directe.
    ///
    /// Tous les nœuds d'une réconciliation naissent ensemble, en un commit.
    /// Dans une étape annulable, la marque est retirée dans l'étape : défaire
    /// l'ajout la remet au lieu d'un `tree.delete` de Loro.
    pub(super) born: Option<Split<'a>>,
    /// Heure Unix (s) des marques de cette réconciliation (t-770).
    pub(super) now: i64,
    /// Time budget of each text diff, in milliseconds (see [`sync_text`]).
    pub(super) diff_budget_ms: f64,
}

impl Writer<'_> {
    /// Retire la marque de naissance d'un nœud pré-créé par `sync_deck` (t-776).
    pub(super) fn unborn(&self, meta: &LoroMap) -> Res {
        if self.born.is_some() {
            meta.delete(&self.mark_key).context(LoroSnafu)?;
        }
        Ok(())
    }

    /// Amène `map` à l'état de `obj`.
    pub(super) fn sync_map(&self, map: &LoroMap, obj: &Map<String, Value>, ctx: Ctx) -> Res {
        let owner = matches!(ctx, Ctx::Slide | Ctx::Element);
        let schema = obj.get("kind").and_then(Value::as_str).and_then(|k| self.registry.get(k));
        let schema = schema.map(|w| w.params.as_slice());
        let empty = Map::new();
        let params = obj.get("params").and_then(Value::as_object).unwrap_or(&empty);
        // Temps 0, avant toute écriture : `apply` ne revient pas en arrière,
        // un deck trop profond ne doit pas laisser le deck à moitié écrit.
        let mut wanted = match ctx {
            Ctx::Deck => wanted_slides(self.registry, obj.get(SLIDES).map(elements).unwrap_or_default())?,
            _ => Vec::new(),
        };
        // Structure toujours présente : jamais de création concurrente d'une même clé.
        for key in ctx.texts() {
            text_at(map, key)?;
        }
        for key in ctx.trees() {
            tree_at(map, key)?;
        }
        for key in ctx.maps() {
            map_at(map, key)?;
        }
        let stale: Vec<String> =
            map.keys().map(|k| k.to_string()).filter(|k| !obj.contains_key(k) && !ctx.reserved(k)).collect();
        for key in stale {
            match ctx.kind(&key) {
                // `params` d'une slide ou d'un élément : réconcilié plus bas.
                Kind::Nested(Ctx::Params) if owner => {}
                // Absent = vide : on vide, la clé reste.
                Kind::Prose => sync_text(&text_at(map, &key)?, "", self.diff_budget_ms)?,
                Kind::Rich => super::rich::sync(&rich_at(map, &key)?, &Value::Array(Vec::new()), self.diff_budget_ms)?,
                // Plus de slides voulues : toutes sont marquées.
                Kind::Slides => self.sync_deck(&deck_tree_at(map)?, &[], self.moves)?,
                // Jamais rendus par `Ctx::kind` : un slot, une liste ou un hôte n'existe que dans les paramètres.
                Kind::Slot | Kind::List | Kind::Host => return ContainerOutsideParamsSnafu.fail(),
                // Carte toujours présente : vidée, jamais retirée.
                Kind::Nested(child) if ctx.maps().contains(&key.as_str()) => {
                    self.sync_map(&map_at(map, &key)?, &Map::new(), child)?;
                }
                Kind::Atom | Kind::Nested(_) => map.delete(&key).context(LoroSnafu)?,
            }
        }
        for (key, value) in obj {
            match ctx.kind(key) {
                Kind::Nested(Ctx::Params) if owner => {}
                Kind::Prose => {
                    sync_text(&text_at(map, key)?, value.as_str().unwrap_or_default(), self.diff_budget_ms)?;
                }
                Kind::Rich => super::rich::sync(&rich_at(map, key)?, value, self.diff_budget_ms)?,
                Kind::Slides => self.sync_deck(&deck_tree_at(map)?, &std::mem::take(&mut wanted), self.moves)?,
                // Jamais rendus par `Ctx::kind` : un slot, une liste ou un hôte n'existe que dans les paramètres.
                Kind::Slot | Kind::List | Kind::Host => return ContainerOutsideParamsSnafu.fail(),
                Kind::Atom => set_value(map, key, json_to_loro(value))?,
                Kind::Nested(child) => match value {
                    Value::Object(o) => self.sync_map(&map_at(map, key)?, o, child)?,
                    v => set_value(map, key, json_to_loro(v))?,
                },
            }
        }
        if owner {
            // Toujours créée, même vide : deux premiers paramètres posés en
            // concurrence ne créent pas chacun leur carte (parade t-188).
            // Les éléments sont les descendants du nœud dans l'arbre du deck.
            self.sync_params(&map_at(map, "params")?, params, schema)?;
        }
        Ok(())
    }

    /// Amène les paramètres `map` d'un widget aux paramètres déclarés
    /// `params` (s'il est connu) à l'état de `obj`.
    fn sync_params(&self, map: &LoroMap, obj: &Map<String, Value>, params: Option<&[ParamSchema]>) -> Res {
        self.sync_fields(map, obj, params, param_kind)
    }

    /// Amène l'item `map` d'une liste aux colonnes `columns` à l'état de
    /// `obj` : son `id` en valeur (clé de réconciliation, voir [`item_id`]),
    /// ses colonnes comme des paramètres.
    fn sync_item(&self, map: &LoroMap, obj: &Map<String, Value>, columns: Option<&[ParamSchema]>) -> Res {
        self.sync_fields(map, obj, columns, column_kind)
    }

    /// Amène les champs `map` (paramètres d'un widget ou colonnes d'un
    /// item), déclarés par `fields`, à l'état de `obj` ; `kind` donne la
    /// catégorie de chacun.
    ///
    /// Un champ absent de `obj` est vidé s'il a un conteneur (texte, texte
    /// riche, liste), retiré sinon ; chaque champ `plain`, `rich` ou `list`
    /// déclaré est présent, vide au besoin (parade t-188). Un slot n'est pas
    /// dans `map` : ses éléments sont dans l'arbre du deck (`tree.rs`).
    fn sync_fields(
        &self,
        map: &LoroMap,
        obj: &Map<String, Value>,
        fields: Option<&[ParamSchema]>,
        kind: fn(Option<&[ParamSchema]>, &str, &Value) -> Kind,
    ) -> Res {
        let stale: Vec<String> = map.keys().map(|k| k.to_string()).filter(|k| !obj.contains_key(k)).collect();
        for key in stale {
            if let Some(entry) = map.get(&key) {
                empty_or_delete(map, &key, entry, self.diff_budget_ms)?;
            }
        }
        for (name, kind) in declared(fields).filter(|(name, _)| !obj.contains_key(*name)) {
            match kind {
                Kind::Prose => drop(text_at(map, name)?),
                Kind::Rich => drop(rich_at(map, name)?),
                Kind::List => drop(items_at(map, name)?),
                // Pas créé d'avance : la forme du dataset est une donnée ; un
                // slot vit dans l'arbre du deck.
                Kind::Host | Kind::Slot | Kind::Slides | Kind::Atom | Kind::Nested(_) => {}
            }
        }
        for (key, value) in obj {
            match kind(fields, key, value) {
                Kind::Prose => {
                    sync_text(&text_at(map, key)?, value.as_str().unwrap_or_default(), self.diff_budget_ms)?;
                }
                Kind::Rich => super::rich::sync(&rich_at(map, key)?, value, self.diff_budget_ms)?,
                // Écrit dans l'arbre du deck (`tree.rs`) : une valeur
                // restée sous ce nom est retirée.
                Kind::Slot => {
                    if map.get(key).is_some() {
                        map.delete(key).context(LoroSnafu)?;
                    }
                }
                // Jamais rendu par `param_kind` ni `column_kind` : les slides seules.
                Kind::Slides => return SlidesInParamsSnafu.fail(),
                Kind::List => {
                    let columns = columns(fields, key);
                    Self::sync_list(&items_at(map, key)?, elements(value), &|m, o| self.sync_item(m, o, columns))?;
                }
                Kind::Host => match value {
                    Value::Object(o) => self.sync_host(&map_at(map, key)?, o)?,
                    v => set_value(map, key, json_to_loro(v))?,
                },
                Kind::Atom | Kind::Nested(_) => set_value(map, key, json_to_loro(value))?,
            }
        }
        Ok(())
    }
}

pub(super) fn item_id(list: &LoroMovableList, i: usize) -> String {
    match list.get(i) {
        Some(ValueOrContainer::Container(Container::Map(m))) => match m.get("id") {
            Some(ValueOrContainer::Value(LoroValue::String(s))) => s.to_string(),
            _ => String::new(),
        },
        _ => String::new(),
    }
}

/// Clé stable d'une position, qui distingue les occurrences d'un même id.
///
/// `validate` signale les ids vides ou dupliqués (`issue-empty-element-id`,
/// `issue-duplicate-element-id`), mais ne les interdit pas : la réconciliation
/// doit rester correcte face à eux (ni échec, ni divergence), d'où
/// l'appariement par occurrence plutôt que par id nu.
pub(super) fn keyed(ids: &[String]) -> Vec<(String, usize)> {
    let mut seen: HashMap<&str, usize> = HashMap::new();
    ids.iter()
        .map(|id| {
            let n = seen.entry(id.as_str()).or_insert(0);
            let key = (id.clone(), *n);
            *n += 1;
            key
        })
        .collect()
}

impl Writer<'_> {
    /// Réconcilie une collection à `id` : suppressions, puis insertions et
    /// déplacements ([`Self::reorder`]) ; `each` amène chaque objet à son état.
    pub(super) fn sync_list(
        list: &LoroMovableList,
        items: &[Value],
        each: &dyn Fn(&LoroMap, &Map<String, Value>) -> Res,
    ) -> Res {
        let id_of = |v: &Value| v.get("id").and_then(Value::as_str).unwrap_or_default().to_owned();
        let wanted: Vec<String> = items.iter().map(id_of).collect();
        let current: Vec<String> = (0..list.len()).map(|i| item_id(list, i)).collect();
        let insert = |at: usize, _: &str| list.insert_container(at, LoroMap::new()).map(drop).context(LoroSnafu);
        let mut visit = |at: usize| match (list.get(at), items.get(at).and_then(Value::as_object)) {
            (Some(ValueOrContainer::Container(Container::Map(m))), Some(obj)) => each(&m, obj),
            _ => Ok(()),
        };
        Self::reorder(list, &current, &wanted, &insert, &mut visit, Moves::Greedy)
    }

    /// Brings the order of `list`, of ids `current`, to `wanted`: removals, then inserts
    /// (`insert`) and moves; `visit` then sees each position once. Serves list items, columns
    /// and rows; slides and elements are in the deck tree (`tree/deck.rs`).
    ///
    /// Pairs by occurrence ([`keyed`]). [`Moves::Greedy`] places each position in turn, moving
    /// whatever belongs there; [`Moves::Fewest`] keeps a longest run of ids already in order in
    /// place and moves only the others, each right after its predecessor in `wanted`.
    ///
    /// All `mov`s share the application's commit: since Loro 1.17 (loro#1138)
    /// one undo item may carry several of them (t-893, formerly t-263).
    pub(super) fn reorder(
        list: &LoroMovableList,
        current: &[String],
        wanted: &[String],
        insert: &dyn Fn(usize, &str) -> Res,
        visit: &mut dyn FnMut(usize) -> Res,
        moves: Moves,
    ) -> Res {
        let wanted_keys = keyed(wanted);
        let rank: HashMap<&(String, usize), usize> = wanted_keys.iter().enumerate().map(|(i, k)| (k, i)).collect();
        let all = keyed(current);
        for i in (0..all.len()).rev() {
            if !rank.contains_key(&all[i]) {
                list.delete(i, 1).context(LoroSnafu)?;
            }
        }
        let mut keys: Vec<(String, usize)> = all.into_iter().filter(|k| rank.contains_key(k)).collect();
        let stable: HashSet<(String, usize)> = match moves {
            Moves::Greedy => HashSet::new(),
            Moves::Fewest => {
                let ranks: Vec<usize> = keys.iter().filter_map(|k| rank.get(k).copied()).collect();
                keys.iter().zip(lis(&ranks)).filter(|(_, keep)| *keep).map(|(k, _)| k.clone()).collect()
            }
        };
        let mut pos: HashMap<(String, usize), usize> = keys.iter().cloned().enumerate().map(|(i, k)| (k, i)).collect();
        for (target, key) in wanted_keys.iter().enumerate() {
            if stable.contains(key) {
                continue;
            }
            let anchor = target.checked_sub(1).and_then(|p| pos.get(&wanted_keys[p]).copied());
            if let Some(from) = pos.get(key).copied() {
                let to = match anchor {
                    Some(a) if a > from => a,
                    Some(a) => a + 1,
                    None => 0,
                };
                if to != from {
                    list.mov(from, to).context(LoroSnafu)?;
                    let entry = keys.remove(from);
                    keys.insert(to, entry);
                    reindex(&keys, &mut pos, from.min(to), from.max(to) + 1);
                }
            } else {
                let at = anchor.map_or(0, |a| a + 1);
                insert(at, &key.0)?;
                keys.insert(at, key.clone());
                reindex(&keys, &mut pos, at, keys.len());
            }
        }
        // Défense en profondeur : l'appariement par occurrence ne devrait
        // jamais laisser de position au-delà de `wanted`, mais des ids vides
        // ou dupliqués le rendent fragile ; on s'en assure explicitement.
        if list.len() > wanted.len() {
            list.delete(wanted.len(), list.len() - wanted.len()).context(LoroSnafu)?;
        }
        for at in 0..wanted.len() {
            visit(at)?;
        }
        Ok(())
    }
}

/// How [`Writer::reorder`] chooses the entries it moves.
#[derive(Clone, Copy)]
pub(super) enum Moves {
    /// Each position in turn takes its entry: list items and columns, whose merges with
    /// concurrent removals and undos the regressions pin (`issue_0652`).
    Greedy,
    /// Only entries outside a longest in-order run move: data rows, so moving one row is one
    /// `mov` and a concurrent move of another row keeps both.
    Fewest,
}

/// Met à jour les positions de `keys[from..to]`.
fn reindex(keys: &[(String, usize)], pos: &mut HashMap<(String, usize), usize>, from: usize, to: usize) {
    for (i, k) in keys.iter().enumerate().take(to).skip(from) {
        pos.insert(k.clone(), i);
    }
}

#[cfg(test)]
#[path = "write_tests.rs"]
mod write_tests;
