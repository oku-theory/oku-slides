//! Mode pack, pack de layouts : une op sur la slide d'un layout s'écrit dans son exemple.
//!
//! Les exemples du manifeste édité sont la seule source des valeurs d'exemple
//! (`widget_examples`). La slide `layout-<nom>` du deck de travail n'en est que
//! l'aperçu : une transaction qui la change (réglage, liste, grille, éléments,
//! saisie sur la scène) passe par la version de la séance (une étape
//! d'annulation, reprise comme toute écriture du pack), puis la slide est
//! refaite depuis l'exemple (`realign_layouts`). Un texte vidé y reste `""`
//! (t-497) : la slide, elle, ne peut pas porter un texte vide.

use serde_json::{Map, Value};
use snafu::{OptionExt, ResultExt};

use std::collections::BTreeMap;
use std::sync::Arc;

use oku_slides_core::{
    Deck, Moved, Op, PackFiles, PackKind, ParamType, ParamValue, Params, Slide, WidgetFile, WidgetSchema,
    check_pack_data,
};
use oku_slides_data::{Data, DataId};

use crate::error::{PackJsonSnafu, PackManifestSnafu, UnknownWidgetSnafu};
use crate::pack::{PackManifest, now_created};
use crate::pack_mode::realign_layouts;
use crate::pack_mode_save::AdoptStep;
use crate::views::PackMode;
use crate::widget_examples::emptied;
use crate::widget_params::same_as;
use crate::widget_preview::preview_params;
use crate::widgets_edit::trial_fits;
use crate::{Mode, Result, Session};

/// Les réglages vidés par `ops` : slide, paramètre et valeur envoyée (`set_param` d'une slide entière).
pub(crate) fn emptying_ops(ops: &[Op]) -> Vec<(String, String, Value)> {
    ops.iter()
        .filter_map(|op| match op {
            Op::SetParam { target, param, value } if target.element.is_none() => {
                Some((target.slide.clone(), param.clone(), value.clone()))
            }
            _ => None,
        })
        .collect()
}

/// Un texte blanc ou une liste vide : une valeur vidée, selon le type du paramètre (`emptied`).
fn is_blank(v: &Value) -> bool {
    v.as_str().is_some_and(|s| s.trim().is_empty()) || v.as_array().is_some_and(Vec::is_empty)
}

/// La valeur vide d'une liste sans minimum ou d'un slot, vidés par une op de liste ou d'élément.
fn emptied_collection(ty: &ParamType) -> Option<Value> {
    match ty {
        ParamType::Slot { .. } => Some(Value::Array(Vec::new())),
        _ => emptied(ty, &Value::Array(Vec::new())),
    }
}

/// Le layout dont `slide` est l'aperçu dans le deck de travail (`layout-<nom>`).
fn layout_of(slide: &Slide) -> Option<WidgetFile> {
    slide.id.strip_prefix("layout-").and_then(WidgetFile::parse)
}

/// L'exemple `example` après le passage de la slide de `before` à `after`.
///
/// Seuls les paramètres changés bougent : présent, il prend sa nouvelle valeur (retirée si
/// elle est la valeur neutre) ; absent, il part, sauf vidé par la dernière op de `emptying`
/// qui le règle, où il garde la valeur vide, ou, sans elle, une liste sans minimum ou un slot
/// vidés par une op de liste ou d'élément (t-497). Les valeurs que le schéma ne lit plus sont
/// retirées (un slot reste).
fn next_example(
    mut example: Map<String, Value>,
    (before, after): (&Params, &Params),
    schema: &WidgetSchema,
    neutral: &Params,
    emptying: &[(&String, &Value)],
) -> Map<String, Value> {
    let keys: std::collections::BTreeSet<&String> = before.0.keys().chain(after.0.keys()).collect();
    for k in keys.into_iter().filter(|k| before.get(k) != after.get(k)) {
        let now = after.get(k).and_then(|v: &ParamValue| serde_json::to_value(v).ok());
        match now {
            Some(v) if same_as(neutral.get(k), &v) => {
                example.remove(k);
            }
            Some(v) => {
                example.insert(k.clone(), v);
            }
            None => {
                let ty = schema.param(k).map(|p| &p.ty);
                // La dernière op d'un lot qui règle le paramètre décide.
                let vide = match emptying.iter().rfind(|(p, _)| *p == k) {
                    Some((_, v)) => ty.and_then(|ty| emptied(ty, v)),
                    None => ty.and_then(emptied_collection),
                };
                match vide {
                    Some(v) => example.insert(k.clone(), v),
                    None => example.remove(k),
                };
            }
        }
    }
    // Un réglage vidé alors que la slide n'avait déjà pas la valeur : aucun changement de slide.
    for (k, v) in emptying {
        if before.get(k).is_none()
            && after.get(k).is_none()
            && let Some(empty) = schema.param(k).and_then(|p| emptied(&p.ty, v))
        {
            example.insert((*k).clone(), empty);
        }
    }
    // Un slot (les éléments posés sur la slide) ne se règle pas par une valeur : `trial_fits` le refuserait.
    let slot = |k: &str| schema.param(k).is_some_and(|p| matches!(p.ty, ParamType::Slot { .. }));
    example.retain(|k, v| slot(k) || trial_fits(schema, k, v));
    example
}

/// The data of `next` its slides name, for the manifest: an entry `next` keeps as `current`
/// had it keeps its manifest form in `kept` (its `ftl:` markers), any other is written as is.
fn example_data(next: &Deck, current: &Deck, kept: &BTreeMap<DataId, Arc<Data>>) -> BTreeMap<DataId, Arc<Data>> {
    next.data
        .iter()
        .filter(|(id, _)| !next.data_users(id).is_empty())
        .map(|(id, data)| {
            let unchanged = current.data.get(id) == Some(data);
            let entry = kept.get(id).filter(|_| unchanged).unwrap_or(data);
            (id.clone(), entry.clone())
        })
        .collect()
}

impl Session {
    /// In pack mode, the write putting into the layout examples what `next` (the working deck
    /// after `ops`) changes on the layout slides, rendered; `None` when it changes none: the
    /// caller writes `next` as any transaction. Nothing is written yet: a failure changes nothing.
    pub(crate) fn layout_examples_write(&mut self, next: &Deck, ops: &[Op]) -> Result<Option<ExamplesWrite>> {
        let Mode::Pack { edit, .. } = &self.mode else { return Ok(None) };
        let edit = edit.clone();
        let emptying = emptying_ops(ops);
        let current = self.doc.sources.deck();
        // A layout pack's examples name its data: a data edit is an example edit too.
        let data_changed = edit.kind == PackKind::Layouts && next.data != current.data;
        let changed: Vec<(&Slide, &Slide, WidgetFile)> = next
            .slides
            .iter()
            .filter_map(|after| {
                let name = layout_of(after)?;
                let before = current.slide(&after.id)?;
                let empties = emptying.iter().any(|(s, _, v)| *s == after.id && is_blank(v));
                (before.params != after.params || empties).then_some((before, after, name))
            })
            .collect();
        if changed.is_empty() && !data_changed {
            return Ok(None);
        }
        let t = self.widget_target(None)?;
        let mut manifest = PackManifest::from_files(&t.files).context(PackManifestSnafu { id: t.id })?;
        let examples_before = manifest.examples.clone();
        let data_before = manifest.data.clone();
        if t.kind == PackKind::Layouts {
            manifest.data = example_data(next, current, &manifest.data);
            check_pack_data(&manifest.data).context(PackManifestSnafu { id: t.id })?;
        }
        for (before, after, name) in &changed {
            let schema = self.registry.get(&after.kind).context(UnknownWidgetSnafu { name: name.as_str() })?;
            let neutral = preview_params(schema, &Map::new(), &self.localizer);
            let theirs: Vec<(&String, &Value)> =
                emptying.iter().filter(|(s, _, _)| *s == after.id).map(|(_, p, v)| (p, v)).collect();
            let example = manifest.examples.remove(name).unwrap_or_default();
            let example = next_example(example, (&before.params, &after.params), schema, &neutral, &theirs);
            if !example.is_empty() {
                manifest.examples.insert(name.clone(), example);
            }
        }
        // Rien de changé dans les exemples (une valeur neutre réglée à l'identique) : transaction ordinaire.
        if manifest.examples == examples_before && manifest.data == data_before {
            return Ok(None);
        }
        manifest.parent.clone_from(&edit.parent);
        manifest.created = now_created();
        let files = manifest.to_files(t.kind, t.files.widgets().clone()).context(PackJsonSnafu { id: t.id })?;
        let mut deck = next.clone();
        realign_layouts(&mut deck, &manifest, &files, &self.localizer);
        // Rendered before the write: a failure leaves neither version nor step.
        self.render_deck(&deck)?;
        #[cfg(test)]
        if std::mem::take(&mut self.failpoints.sources_apply) {
            return crate::error::NotRenderedSnafu.fail()?;
        }
        Ok(Some(ExamplesWrite { deck, files, edit }))
    }

    /// Writes `write` (`layout_examples_write`) with the session's version: the whole
    /// transaction (deck params included) in one step `label`, of key `merge`; the elements of
    /// `moves` keep their node.
    pub(crate) fn write_layout_examples(
        &mut self,
        write: ExamplesWrite,
        label: &str,
        merge: Option<&str>,
        moves: &[Moved],
    ) -> Result<()> {
        let ExamplesWrite { deck, files, edit } = write;
        self.adopt_session_version(deck, files, &edit, false, AdoptStep::Op(label, merge, moves))?;
        self.rerender()?;
        self.mark_dirty();
        self.persist(true);
        Ok(())
    }
}

/// The layout examples an apply in pack mode writes, rendered (`Session::layout_examples_write`).
#[derive(Debug)]
pub(crate) struct ExamplesWrite {
    /// The working deck, its layouts realigned on the new examples.
    deck: Deck,
    /// The pack's files with the new examples.
    files: PackFiles,
    /// The pack the tab edits.
    edit: PackMode,
}

#[cfg(test)]
#[path = "layout_examples_tests.rs"]
mod layout_examples_tests;
