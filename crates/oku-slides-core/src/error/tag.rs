//! Refusals of the tag ops: a name taken, too many tags, a stamp the op cannot use.

use std::fmt;

use oku_slides_data::quoted;
use oku_slides_i18n::{FluentValue, Localizer};

/// Why a tag op is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TagFault {
    /// Another tag has this name, ignoring case.
    Duplicate { name: String },
    /// The deck already has `max` tags.
    TooMany { max: usize },
    /// `tag_version` shares its batch with other ops.
    NotAlone,
    /// Queries read the tag `tag`, by name or through `PREVIOUS`; `data` names the first of
    /// them, `more` counts the rest.
    InUse { tag: String, data: Vec<String>, more: usize },
    /// An external batch gives the stamp only `prepare_ops` sets.
    StampExternal,
    /// `tag_version` applied without the stamp `prepare_ops` sets.
    Unstamped,
    /// The stamp's frontier or base list passes its bound.
    TooLarge,
    /// No tag with this id in the deck.
    Missing { tag: String },
}

/// Kind of a [`TagFault`], for [`crate::OpErrorKind::TagRefused`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TagFaultKind {
    /// Tag name already taken.
    Duplicate,
    /// Deck at its tag limit.
    TooMany,
    /// `tag_version` with other ops.
    NotAlone,
    /// Tag read by queries.
    InUse,
    /// Stamp given by an external caller.
    StampExternal,
    /// `tag_version` without a stamp.
    Unstamped,
    /// Stamp past its bounds.
    TooLarge,
    /// No tag with this id.
    Missing,
}

impl TagFault {
    pub(crate) fn kind(&self) -> TagFaultKind {
        match self {
            TagFault::Duplicate { .. } => TagFaultKind::Duplicate,
            TagFault::TooMany { .. } => TagFaultKind::TooMany,
            TagFault::NotAlone => TagFaultKind::NotAlone,
            TagFault::InUse { .. } => TagFaultKind::InUse,
            TagFault::StampExternal => TagFaultKind::StampExternal,
            TagFault::Unstamped => TagFaultKind::Unstamped,
            TagFault::TooLarge => TagFaultKind::TooLarge,
            TagFault::Missing { .. } => TagFaultKind::Missing,
        }
    }

    /// What the fault names: a tag name or id.
    pub(crate) fn subject(&self) -> Option<&str> {
        match self {
            TagFault::Duplicate { name } => Some(name),
            TagFault::InUse { tag, .. } | TagFault::Missing { tag } => Some(tag),
            TagFault::TooMany { .. }
            | TagFault::NotAlone
            | TagFault::StampExternal
            | TagFault::Unstamped
            | TagFault::TooLarge => None,
        }
    }

    /// The localized message: names cut to 80 characters.
    pub(crate) fn localize(&self, l: &Localizer) -> String {
        let q = |s: &str| FluentValue::from(quoted(s));
        match self {
            TagFault::Duplicate { name } => l.tr_with("op-tag-duplicate", &[("name", q(name))]),
            TagFault::TooMany { max } => l.tr_with("op-tag-too-many", &[("max", (*max).into())]),
            TagFault::NotAlone => l.tr("op-tag-not-alone"),
            TagFault::InUse { tag, data, more } => {
                l.tr_with("op-tag-in-use", &[("tag", q(tag)), ("data", q(&data.join(", "))), ("more", (*more).into())])
            }
            TagFault::StampExternal => l.tr("op-tag-stamp-external"),
            TagFault::Unstamped => l.tr("op-tag-unstamped"),
            TagFault::TooLarge => l.tr("op-tag-too-large"),
            TagFault::Missing { tag } => l.tr_with("op-tag-missing", &[("tag", q(tag))]),
        }
    }
}

impl fmt::Display for TagFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TagFault::Duplicate { name } => write!(f, "a tag is already named {name}"),
            TagFault::TooMany { max } => write!(f, "the deck already has {max} tags"),
            TagFault::NotAlone => write!(f, "tag_version must be alone in its batch"),
            TagFault::InUse { tag, data, more } => {
                write!(f, "tag {tag} is read by {}", data.join(", "))?;
                if *more > 0 { write!(f, " and {more} more") } else { Ok(()) }
            }
            TagFault::StampExternal => write!(f, "the tag stamp is internal"),
            TagFault::Unstamped => write!(f, "tag_version was not prepared"),
            TagFault::TooLarge => write!(f, "the tag stamp passes its bounds"),
            TagFault::Missing { tag } => write!(f, "no tag {tag}"),
        }
    }
}
