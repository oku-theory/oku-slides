//! Faults of a widget declaration, read from the render probe.

/// Fault of a widget declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SchemaFault {
    /// A widget or parameter without a name.
    EmptyName,
    /// Two widgets with the same name in a pack.
    DuplicateWidget,
    /// Two parameters with the same name in a widget.
    DuplicateParam,
    /// A `choice` parameter without values.
    EmptyChoice,
    /// The default of a `choice` is not among its values.
    DefaultNotInChoice,
    /// A parameter's default does not match its type (or, for a number, is outside
    /// `min`/`max`).
    DefaultWrongType,
    /// Only a `plain` parameter binds to `deck.params`.
    BindNotPlain,
    /// A slot accepts a missing widget, or one that is not an element.
    UnknownSlotKind,
    /// A list without columns.
    EmptyList,
    /// A list column type that is not allowed.
    ColumnType,
    /// A reserved parameter or column name (`id`, `kind`), or one containing `/`.
    ReservedName,
    /// A list's `max` is below its `min`.
    ListBounds,
    /// A list's default exceeds its size bounds (items, cells).
    ListDefaultTooLarge,
    /// A nested list (a `list` column) has a `list` column itself: one level only.
    ListDepth,
    /// A nested list's default (its own, or a parent row's) has fewer items than its
    /// `min`.
    ListDefaultBelowMin,
    /// A slide declares `grow` or `typography`, reserved for elements.
    SlideSizing,
    /// A widget's category does not match its pack's kind.
    PackCategory,
    /// A registry widget without a namespace (a registry is always read qualified).
    Unqualified,
    /// A schema text or list over its cap.
    ///
    /// A name, label, value, default or description too long, or too many choice values or
    /// accepted widgets (see `check_widget`).
    TooLong,
    /// `figure` set on a parameter other than an unbound `plain` one, top-level or a flat list column.
    FigureNotPlain,
    /// The default of a key figure is not a number (`is_figure`).
    FigureDefault,
}

impl std::fmt::Display for SchemaFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            SchemaFault::EmptyName => "empty name",
            SchemaFault::DuplicateWidget => "duplicate widget",
            SchemaFault::DuplicateParam => "duplicate parameter",
            SchemaFault::EmptyChoice => "empty choice",
            SchemaFault::DefaultNotInChoice => "default not in choice",
            SchemaFault::DefaultWrongType => "default wrong type",
            SchemaFault::BindNotPlain => "bind not plain",
            SchemaFault::UnknownSlotKind => "unknown slot kind",
            SchemaFault::EmptyList => "list without columns",
            SchemaFault::ColumnType => "column type not allowed in a list",
            SchemaFault::ReservedName => "reserved parameter name",
            SchemaFault::ListBounds => "list max below min",
            SchemaFault::ListDefaultTooLarge => "list default exceeds the list size limits",
            SchemaFault::ListDepth => "list nested more than one level",
            SchemaFault::ListDefaultBelowMin => "nested list default below its min",
            SchemaFault::SlideSizing => "slide declares grow or typography",
            SchemaFault::PackCategory => "widget category differs from its pack kind",
            SchemaFault::Unqualified => "registry widget without a namespace",
            SchemaFault::TooLong => "a name, label, value, description or list over its cap",
            SchemaFault::FigureNotPlain => {
                "figure set on a parameter that is not plain and unbound, top-level or a flat list column"
            }
            SchemaFault::FigureDefault => "figure default is not a number",
        })
    }
}

impl SchemaFault {
    pub(super) fn message_id(self) -> &'static str {
        match self {
            SchemaFault::EmptyName => "widget-fault-empty-name",
            SchemaFault::DuplicateWidget => "widget-fault-duplicate-widget",
            SchemaFault::DuplicateParam => "widget-fault-duplicate-param",
            SchemaFault::EmptyChoice => "widget-fault-empty-choice",
            SchemaFault::DefaultNotInChoice => "widget-fault-default-not-in-choice",
            SchemaFault::DefaultWrongType => "widget-fault-default-wrong-type",
            SchemaFault::BindNotPlain => "widget-fault-bind-not-plain",
            SchemaFault::UnknownSlotKind => "widget-fault-unknown-slot-kind",
            SchemaFault::EmptyList => "widget-fault-empty-list",
            SchemaFault::ColumnType => "widget-fault-column-type",
            SchemaFault::ReservedName => "widget-fault-reserved-name",
            SchemaFault::ListBounds => "widget-fault-list-bounds",
            SchemaFault::ListDefaultTooLarge => "widget-fault-list-default-too-large",
            SchemaFault::ListDepth => "widget-fault-list-depth",
            SchemaFault::ListDefaultBelowMin => "widget-fault-list-default-below-min",
            SchemaFault::SlideSizing => "widget-fault-slide-sizing",
            SchemaFault::PackCategory => "widget-fault-pack-category",
            SchemaFault::Unqualified => "widget-fault-unqualified",
            SchemaFault::TooLong => "widget-fault-too-long",
            SchemaFault::FigureNotPlain => "widget-fault-figure-not-plain",
            SchemaFault::FigureDefault => "widget-fault-figure-default",
        }
    }
}
