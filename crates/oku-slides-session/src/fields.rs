//! Champs éditables d'une slide pour l'interface : boîte rendue, texte tel
//! que saisi, dans l'ordre de Tab (`Slide::text_fields`).

use std::borrow::Cow;

use serde::Serialize;

use oku_slides_core::{
    Deck, ListPath, ParamSchema, ParamType, Slide, TextField, WidgetRegistry, paragraphs_to_markdown,
};
use oku_slides_render::{FieldBox, FieldSide, TextStyle};

/// Objet qui porte un champ.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum OwnerKind {
    /// A parameter of the slide itself.
    Slide,
    /// A parameter of an element placed on the slide.
    Element,
}

/// Nature du texte d'un champ : une ligne brute, ou du markdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldKind {
    /// One line of plain text, without formatting.
    Plain,
    /// Editing markdown, one paragraph per line.
    Rich,
}

/// Un champ éditable en place, posé sur son texte rendu.
#[derive(Debug, Serialize)]
pub struct FieldView<'a> {
    /// Id de la slide ou de l'élément qui porte le champ.
    pub owner: &'a str,
    /// Slide or element: says what `owner` refers to.
    pub owner_kind: OwnerKind,
    /// Widget de l'objet (`kind`).
    pub widget: &'a str,
    /// Nom du champ : le paramètre, `liste/id/colonne` pour un item de liste, ou
    /// `liste/id/sous-liste/sous-id/colonne` pour un item imbriqué.
    pub field: Cow<'a, str>,
    /// Pour un item : le chemin de sa liste, le paramètre `list` ou `liste/id/colonne`
    /// pour un item d'une liste imbriquée.
    pub list: Option<Cow<'a, str>>,
    /// Pour un item : son id.
    pub item: Option<&'a str>,
    /// Paramètre, ou colonne de la liste pour un item.
    pub column: &'a str,
    /// Plain text or markdown: picks the in-place editor.
    pub kind: FieldKind,
    /// Libellé du paramètre dans le schéma du widget.
    pub label: Option<&'a str>,
    /// Texte tel que saisi ; markdown, un paragraphe par ligne, pour `rich`.
    pub text: Cow<'a, str>,
    /// Sans texte : placeholder à dessiner par l'interface.
    pub empty: bool,
    /// Lié à un paramètre du deck (`bind`) : sa valeur est celle du deck.
    pub bound: bool,
    /// Champ vide sans place au rendu : dessiné avant ou après son ancre.
    pub side: Option<FieldSide>,
    /// Left edge of the rendered text, in pt from the page's left edge.
    pub x: f64,
    /// Top edge of the rendered text, in pt from the top of the page.
    pub y: f64,
    /// Width of the rendered text, in pt.
    pub w: f64,
    /// Height of the rendered text, in pt.
    pub h: f64,
    /// Zone disponible pour le texte : début et largeur (contient la boîte).
    pub ax: f64,
    /// Width of the available area, in pt (at least `w`).
    pub aw: f64,
    /// Typographie du rendu, pour un éditeur calé sur le texte.
    pub style: Option<&'a TextStyle>,
}

/// Texte d'un paramètre `plain` de la slide : la valeur liée (`bind`)
/// l'emporte, comme au rendu (`_args`).
pub(crate) fn slide_text<'d>(
    deck: &'d Deck,
    slide: &'d Slide,
    registry: &WidgetRegistry,
    field: &str,
) -> Option<&'d str> {
    let bind = registry.get(&slide.kind).and_then(|w| w.param(field)).and_then(|p| p.bind.as_deref());
    match bind {
        Some(key) => deck.params.field(key),
        None => slide.params.text(field),
    }
}

/// The object `owner` of `slide` (the slide or one of its elements): what it is and its widget.
pub(crate) fn owner_of<'a>(slide: &'a Slide, owner: &str) -> Option<(OwnerKind, &'a str)> {
    if owner == slide.id {
        return Some((OwnerKind::Slide, slide.kind.as_str()));
    }
    slide.locate(owner).map(|l| (OwnerKind::Element, l.element.kind.as_str()))
}

/// The schema of the param `column` of a `kind` object, or of the column `column` of its list
/// at path `list` ([`ListPath`]).
fn schema_of<'a>(
    registry: &'a WidgetRegistry,
    kind: &str,
    list: Option<&str>,
    column: &str,
) -> Option<&'a ParamSchema> {
    let params = &registry.get(kind)?.params;
    match list {
        None => params.iter().find(|p| p.name == column),
        Some(path) => {
            let ParamType::List { item, .. } = &ListPath::parse(path)?.schema(params)?.ty else { return None };
            item.iter().find(|c| c.name == column)
        }
    }
}

/// The item id in `field`, the name `list/<id>/column` of an item's field.
fn item_of<'f>(field: &'f str, list: &str, column: &str) -> Option<&'f str> {
    field.strip_prefix(list)?.strip_prefix('/')?.strip_suffix(column)?.strip_suffix('/')
}

/// Texte du champ `tf` de `slide`, tel que saisi ; markdown pour `rich`.
///
/// Pour un item de liste : la colonne de l'item.
pub(crate) fn field_text<'a>(deck: &'a Deck, tf: &TextField<'a>) -> Cow<'a, str> {
    let column = tf.param.name.as_str();
    match tf.param.bind.as_deref() {
        // Paramètre lié (`plain` seulement, jamais une colonne) : la valeur du deck, où les ops l'écrivent.
        Some(key) if tf.list.is_none() => Cow::Borrowed(deck.params.field(key).unwrap_or_default()),
        _ if tf.param.ty == ParamType::Rich => {
            Cow::Owned(paragraphs_to_markdown(tf.values.rich(column).unwrap_or_default()))
        }
        _ => Cow::Borrowed(tf.values.text(column).unwrap_or_default()),
    }
}

/// Champs de `slide` dont le rendu a posé une boîte sur `boxes`, dans
/// l'ordre de Tab. Un paramètre sans boîte (`author`, `date` de la
/// couverture) n'est pas éditable en place : il est omis.
///
/// The text is read in `filled`, the deck with its bound lists filled (`list_read`); `slide` is
/// the slide as stored. A field of a list `fixed` says offers no edit (owner, list param: over
/// a query data, or pending) is omitted.
pub(crate) fn field_views<'a>(
    filled: &Deck,
    slide: &'a Slide,
    registry: &'a WidgetRegistry,
    boxes: &'a [FieldBox],
    locale: &str,
    fixed: &dyn Fn(&str, &str) -> bool,
) -> Vec<FieldView<'a>> {
    let Some(read) = filled.slide(&slide.id) else { return Vec::new() };
    let views: Vec<FieldView<'a>> = read
        .text_fields(registry)
        .into_iter()
        .filter_map(|tf| {
            let name = tf.name();
            let b = boxes.iter().find(|b| b.owner == tf.owner_id && b.field == name)?;
            let top = tf.outer.or(tf.list).map(|(param, _)| param);
            if top.is_some_and(|param| fixed(&b.owner, param)) {
                return None;
            }
            let (owner_kind, widget) = owner_of(slide, &b.owner)?;
            let list = tf.list_path();
            let param = schema_of(registry, widget, list.as_deref(), &tf.param.name)?;
            let item = match &list {
                Some(path) => Some(item_of(&b.field, path, &param.name)?),
                None => None,
            };
            let rich = param.ty == ParamType::Rich;
            Some(FieldView {
                owner: &b.owner,
                owner_kind,
                widget,
                field: Cow::Borrowed(b.field.as_str()),
                list: list.map(|p| Cow::Owned(p.into_owned())),
                item,
                column: param.name.as_str(),
                kind: if rich { FieldKind::Rich } else { FieldKind::Plain },
                label: param.label.as_ref().and_then(|t| t.pick(locale)),
                text: Cow::Owned(field_text(filled, &tf).into_owned()),
                empty: b.empty,
                bound: param.bind.is_some() && tf.list.is_none(),
                side: b.side,
                x: b.x,
                y: b.y,
                w: b.w,
                h: b.h,
                ax: b.ax.unwrap_or(b.x).min(b.x),
                aw: b.aw.unwrap_or(b.w).max(b.w),
                style: b.style.as_ref(),
            })
        })
        .collect();
    let ours = boxes.iter().filter(|b| b.owner == slide.id || slide.locate(&b.owner).is_some());
    for b in ours {
        if !views.iter().any(|v| v.owner == b.owner && v.field == b.field) {
            tracing::debug!(owner = %b.owner, field = %b.field, "champ rendu sans paramètre texte déclaré");
        }
    }
    views
}

#[cfg(test)]
#[path = "fields_tests.rs"]
mod fields_tests;
