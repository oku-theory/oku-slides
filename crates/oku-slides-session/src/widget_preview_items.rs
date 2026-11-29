//! Items et listes de la vue d'aperçu d'un widget : les poignées de liste
//! (ajouter, retirer, déplacer) de l'aperçu, comme sur la scène
//! (`items.rs`), pour le seul widget montré.
//!
//! La slide d'aperçu porte les valeurs d'exemple du widget : l'interface y
//! écrit chaque changement (`edit_example_list`), jamais dans le deck.

use oku_slides_core::{Slide, WidgetRegistry};
use oku_slides_render::ItemBox;

use crate::fields::owner_of;
use crate::items::{self, ItemView, ListView};

/// Les items des boîtes `boxes` et les listes de `slide` dont le propriétaire
/// est le widget `widget` (la slide d'un widget de slide, l'élément d'aperçu
/// sinon).
pub(crate) fn preview_items<'a>(
    slide: &'a Slide,
    registry: &'a WidgetRegistry,
    boxes: &'a [ItemBox],
    widget: &str,
) -> (Vec<ItemView<'a>>, Vec<ListView<'a>>) {
    let shown = |owner: &str| owner_of(slide, owner).map(|(_, kind)| kind) == Some(widget);
    // The example values hold their lists inline: the slide reads as stored, nothing fixed.
    let fixed = |_: &str, _: &str| false;
    let items =
        items::item_views(slide, slide, registry, boxes, &fixed).into_iter().filter(|i| shown(i.owner)).collect();
    let lists = items::list_views(slide, slide, registry, &fixed).into_iter().filter(|l| shown(l.owner)).collect();
    (items, lists)
}

#[cfg(test)]
#[path = "widget_preview_items_tests.rs"]
mod widget_preview_items_tests;
