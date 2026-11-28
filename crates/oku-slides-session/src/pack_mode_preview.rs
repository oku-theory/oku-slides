//! Les slides d'aperçu d'un pack de widgets, en mode pack.
//!
//! Le deck de travail d'un pack de widgets a une slide hôte par widget
//! d'élément du pack (tous ses fichiers sauf `_commun`), dans l'ordre des
//! fichiers : id `widget-<nom>`, sorte `essentiel/content`, un seul bloc de ce
//! widget, amorcé à sa valeur d'exemple. Elles ne montrent que le style du
//! thème édité sur chaque widget : toute op sur l'une d'elles ou ses éléments
//! est refusée (`PackModePreview`), et l'écriture ou le retrait d'un fichier
//! de widget les réaligne (`realign_widget_previews`).

use std::collections::BTreeSet;

use oku_slides_core::{
    Deck, Element, Op, PackFiles, PackKind, ParamValue, Slide, WidgetFile, item_order, kinds, qualify,
};
use oku_slides_data::DataId;
use oku_slides_i18n::Localizer;
use snafu::ensure;

use crate::error::PackModePreviewSnafu;
use crate::example_text::localized_data;
use crate::pack::PackManifest;
use crate::pack_mode::manifest_example_params;
use crate::{Mode, Result, Session};

/// Préfixe des ids des slides d'aperçu.
const PREVIEW_PREFIX: &str = "widget-";

/// Le slot de `essentiel/content` qui tient le bloc d'aperçu.
const BLOCKS: &str = "blocks";

/// L'id de la slide d'aperçu du widget `name`.
pub(crate) fn preview_slide_id(name: &WidgetFile) -> String {
    format!("{PREVIEW_PREFIX}{}", name.as_str())
}

/// La slide d'aperçu du widget `name` du pack `manifest`, son exemple dans la langue de `l`.
fn preview_slide(manifest: &PackManifest, name: &WidgetFile, l: &Localizer) -> Slide {
    let id = preview_slide_id(name);
    let mut element = Element::new(format!("{id}-block"), &qualify(&manifest.namespace, name.as_str()));
    element.params = manifest_example_params(manifest, name, &element.kind, l);
    let mut slide = Slide::new(id, kinds::essentiel::CONTENT);
    slide.params.set(BLOCKS, ParamValue::Slot(vec![element]));
    slide
}

/// One preview slide per widget of `files`, for pack version `manifest`.
///
/// None for a layout pack.
pub(crate) fn preview_slides(manifest: &PackManifest, files: &PackFiles, l: &Localizer) -> Vec<Slide> {
    if files.kind() != PackKind::Widgets {
        return Vec::new();
    }
    item_order(&manifest.order, files).into_iter().map(|n| preview_slide(manifest, n, l)).collect()
}

/// Aligns the working deck with the widgets of `files`, for pack version `manifest`.
///
/// A removed widget's slide goes; a new widget's slide is added at its
/// example value; the others stay as they are (an adjusted example value
/// does not change them). They follow the version's item order, after the
/// other slides. Nothing for a layout pack.
pub(crate) fn realign_widget_previews(deck: &mut Deck, manifest: &PackManifest, files: &PackFiles, l: &Localizer) {
    if files.kind() != PackKind::Widgets {
        return;
    }
    deck.data = localized_data(manifest.id, &manifest.data, l);
    let (mut kept, others): (Vec<Slide>, Vec<Slide>) =
        std::mem::take(&mut deck.slides).into_iter().partition(|s| s.id.starts_with(PREVIEW_PREFIX));
    deck.slides = others;
    for name in item_order(&manifest.order, files) {
        let id = preview_slide_id(name);
        let slide = match kept.iter().position(|s| s.id == id) {
            Some(i) => kept.swap_remove(i),
            None => preview_slide(manifest, name, l),
        };
        deck.slides.push(slide);
    }
    oku_slides_core::canonicalize(deck);
}

/// The data whose every view `op` changes: an edit, a rename, a retype or a new query.
fn changed_data(op: &Op) -> Option<&DataId> {
    match op {
        Op::EditData { data, .. }
        | Op::RenameData { data, .. }
        | Op::SetColumnType { data, .. }
        | Op::SetQuery { data, .. } => Some(data),
        _ => None,
    }
}

/// The slides `op` changes on `deck`: a data change changes every slide showing the data, or a
/// query reading it.
fn op_slides(deck: &Deck, op: &Op) -> Vec<String> {
    let slides: Vec<&str> = match op {
        Op::EditData { data, .. }
        | Op::RenameData { data, .. }
        | Op::SetColumnType { data, .. }
        | Op::SetQuery { data, .. } => {
            return crate::derived::dependent_views(deck, data).into_iter().map(|v| v.slide).collect();
        }
        Op::SetParam { target, .. }
        | Op::SetKind { target, .. }
        | Op::SetChartOption { target, .. }
        | Op::SetTableOption { target, .. }
        | Op::BindData { target, .. }
        | Op::PutViewData { target, .. }
        | Op::EditList { target, .. } => vec![&target.slide],
        Op::SetStyle { slide, .. }
        | Op::ReplaceStyle { slide, .. }
        | Op::SetFrame { slide, .. }
        | Op::SetCell { slide, .. }
        | Op::SetGrid { slide, .. }
        | Op::ReplaceElement { slide, .. }
        | Op::RemoveElement { slide, .. }
        | Op::RemoveSlide { slide }
        | Op::MoveSlide { slide, .. }
        | Op::SetNotes { slide, .. } => vec![slide],
        Op::MoveElement { slide, to, .. } => vec![slide, &to.owner.slide],
        Op::AddElement { slot, .. } => vec![&slot.owner.slide],
        Op::AddSlide { slide, .. } => vec![&slide.id],
        Op::SetDeckParam { .. }
        | Op::SetTheme { .. }
        | Op::AddPack { .. }
        | Op::RemovePack { .. }
        | Op::SetToken { .. }
        | Op::UnsetToken { .. }
        | Op::SetTokens { .. }
        | Op::SetVar { .. }
        | Op::AddData { .. }
        | Op::RemoveData { .. }
        | Op::KnowledgeWrite { .. }
        | Op::KnowledgeEdit { .. }
        | Op::KnowledgeMove { .. }
        | Op::KnowledgeDelete { .. }
        | Op::TagVersion { .. }
        | Op::RemoveTag { .. } => Vec::new(),
    };
    slides.into_iter().map(str::to_owned).collect()
}

impl Session {
    /// Refuses, while editing a widget pack, a batch that changes a preview slide.
    pub(crate) fn ensure_no_preview_ops(&self, ops: &[Op]) -> Result<()> {
        let Mode::Pack { edit, .. } = &self.mode else { return Ok(()) };
        let previews = edit.kind == PackKind::Widgets;
        // A data's views are walked once: later edits of it change the same slides.
        let mut edited = BTreeSet::new();
        let refused = previews
            && ops
                .iter()
                .filter(|op| changed_data(op).is_none_or(|data| edited.insert(data)))
                .flat_map(|op| op_slides(self.deck(), op))
                .any(|s| s.starts_with(PREVIEW_PREFIX));
        ensure!(!refused, PackModePreviewSnafu);
        Ok(())
    }
}

#[cfg(test)]
#[path = "pack_mode_preview_tests.rs"]
mod pack_mode_preview_tests;
