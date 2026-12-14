op-slide-not-found = Slide not found: { $subject }
op-element-not-found = Element not found: { $subject }
op-duplicate-id = Identifier already in use: { $subject }
op-index-out-of-range = Position out of range
op-invalid-value = Invalid value for { $subject }
op-invalid-value-because = Invalid value for { $subject }: { $reason }
op-value-no-value = the parameter has no value
op-value-grid-tracks = a grid has 1 to 24 columns and rows
op-value-bad-item-id = an item id is a non-empty text without “/”
op-value-missing-item-id = every item needs an id
op-value-too-deep = elements nest too deeply
op-value-empty-path = the path is empty
op-value-not-text = a text or null is expected
op-value-empty-frame = the width and height must be greater than 0
op-value-blocks-off-grid = flow slots are laid out by the slide and a grid hides them; move each element to a free slot first
op-value-outside-grid = the cell is outside the grid
op-value-not-tokens = an object or null is expected
op-value-not-a-slot = this parameter is not a slot
op-value-out-of-bounds = the number is outside its allowed range
op-value-unreadable = the value does not have the expected form
op-value-valign = top, middle or bottom is expected
op-value-weight = a whole number from 100 to 900 is expected
op-value-path = the path is made of M, L, C, Q and Z commands followed by their numbers, starting with M
knowledge-path-empty = the path is empty
knowledge-path-not-absolute = the path must start with /
knowledge-path-bad-segment = a segment is empty, ends with a dot or uses a character other than a-z, 0-9, dot, underscore and hyphen
knowledge-path-dot-segment = a segment must not start with a dot
knowledge-path-reserved = a segment is a reserved system name
knowledge-path-too-deep = the path has too many segments
knowledge-path-too-long = the path is too long
knowledge-path-not-markdown = the file name must end in .md
knowledge-frontmatter-missing = the file must start with a --- frontmatter block
knowledge-frontmatter-unterminated = the frontmatter block has no closing ---
knowledge-frontmatter-too-large = the frontmatter block is too large
knowledge-frontmatter-not-yaml = the frontmatter is not valid YAML
knowledge-frontmatter-not-mapping = the frontmatter must be a mapping with text keys
knowledge-frontmatter-duplicate-key = the frontmatter key "{ $key }" appears twice
knowledge-frontmatter-alias = the frontmatter must not use YAML anchors or aliases
knowledge-frontmatter-tag = the frontmatter must not use YAML tags
knowledge-frontmatter-too-deep = the frontmatter is nested too deeply
knowledge-frontmatter-after-document-end = the frontmatter has text after the YAML document end ...
knowledge-frontmatter-flow-mapping = the frontmatter must be one block mapping, one key per line, without a `...` end
knowledge-frontmatter-type-missing = the frontmatter needs a non-empty type
knowledge-frontmatter-bad-timestamp = the frontmatter value "{ $key }" must be an RFC 3339 date-time with an offset
knowledge-frontmatter-not-allowed = the frontmatter key "{ $key }" is not allowed in this file
knowledge-reason-not-found = no file at this path
knowledge-reason-exists = a file already exists at this path
knowledge-reason-id-missing = a new file needs an id
knowledge-reason-id-invalid = a file id is 32 lowercase hexadecimal digits
knowledge-reason-id-taken = another file already has this id
knowledge-reason-id-mismatch = the file at this path has another id
knowledge-reason-edit-empty-old = the text to replace must not be empty
knowledge-reason-edit-no-match = the text to replace is not in the file
knowledge-reason-edit-ambiguous = the text to replace appears in the file more than once
knowledge-reason-too-many-files = the bundle has too many files
knowledge-reason-file-too-large = the file is too large
knowledge-reason-total-too-large = the bundle is too large
knowledge-reason-over-limit = the knowledge base is past its limits: only deleting files brings it back under
knowledge-no-text-layer = this PDF has no text layer (a scan): export it with text, or paste its text
knowledge-legacy-format = this older Office format cannot be read: save it as .pptx, .docx or .xlsx
knowledge-document-encrypted = this document is protected by a password: save an unprotected copy
knowledge-unsupported-document = this kind of document cannot be imported: PDF, DOCX, PPTX, XLSX, ODS, Markdown or text
knowledge-document-damaged = this document is damaged and cannot be read
knowledge-document-type-mismatch = this file's content does not match its name
knowledge-document-too-large = this document is too large to import
op-knowledge = Knowledge file { $path }: { $reason }
op-unknown-widget = Unknown widget: { $subject }
op-unknown-namespace = This deck has no pack { $pack }.
op-pack-required = The pack { $pack } is needed by { $by }; remove that one first.
op-pack-in-use = The pack { $pack } is still used by { $count ->
    [one] { $count } item
   *[other] { $count } items
}.
op-pack-requirement-missing = The pack { $pack } needs { $required }, which this deck does not have.
op-base-required = Every deck keeps the base widget pack.
op-pack-kind-conflict = This deck already has a pack { $pack } of the other kind (widgets or layouts).
op-theme-cycle = Themes extend each other in a loop: { $chain }.
op-theme-closure = The themes pinned by this deck are not exactly its theme and its parents ({ $namespace }).
op-unknown-param = Unknown parameter: { $subject }
op-param-type-because = Invalid value for { $subject }: { $reason }
op-param-shape-text = { $nullable ->
    [yes] a string or null is expected
   *[no] a string is expected
}
op-param-shape-choice = { $nullable ->
    [yes] one of its values or null is expected
   *[no] one of its values is expected
}
op-param-shape-paragraphs = { $nullable ->
    [yes] a list of paragraphs or null is expected
   *[no] a list of paragraphs is expected
}
op-param-shape-elements = { $nullable ->
    [yes] a list of elements or null is expected
   *[no] a list of elements is expected
}
op-param-shape-flag = { $nullable ->
    [yes] a boolean or null is expected
   *[no] a boolean is expected
}
op-param-shape-number = { $nullable ->
    [yes] a number or null is expected
   *[no] a number is expected
}
op-param-shape-bounded-number = { $nullable ->
    [yes] a number within its bounds or null is expected
   *[no] a number within its bounds is expected
}
op-param-shape-grid = { $nullable ->
    [yes] a grid or null is expected
   *[no] a grid is expected
}
op-param-shape-chart-option = { $nullable ->
    [yes] a chart option or null is expected
   *[no] a chart option is expected
}
op-param-shape-table-option = { $nullable ->
    [yes] a table option or null is expected
   *[no] a table option is expected
}
op-param-shape-chart-or-table-option = { $nullable ->
    [yes] a chart or table option or null is expected
   *[no] a chart or table option is expected
}
op-param-shape-items = { $nullable ->
    [yes] a list of items or null is expected
   *[no] a list of items is expected
}
op-param-shape-list = { $nullable ->
    [yes] a list or null is expected
   *[no] a list is expected
}
op-param-shape-add-element-only = { $nullable ->
    [yes] elements are added through add_element, or null
   *[no] elements are added through add_element
}
op-param-shape-set-param-only = { $nullable ->
    [yes] a value is set through set_param, or null
   *[no] a value is set through set_param
}
op-param-shape-path-option = { $nullable ->
    [yes] a shape path (an object with d) or null is expected
   *[no] a shape path (an object with d) is expected
}
op-item-not-found = No item { $subject }
op-list-full = The list { $subject } is full ({ $max ->
   [one] { $max } item
  *[other] { $max } items
} at most)
op-list-minimum = The list { $subject } needs at least { $min ->
   [one] { $min } item
  *[other] { $min } items
}
op-list-cell-too-long = A cell of the list { $subject } is too long (column { $column })
op-list-id-too-long = An item id of the list { $subject } is too long
op-list-too-many-items = The list { $subject } has too many items ({ $max } at most)
op-list-too-many-fields = The items of the list { $subject } have too many fields ({ $max } at most)
op-list-field-name-invalid = An item of the list { $subject } has an invalid field name
op-slot-rejects = { $subject } is not accepted here
op-wrong-category = { $subject } cannot be used here
op-choice-out-of-range = Value not allowed for { $subject }
transaction-refused = Operation { $index } refused: { $reason }

sources-unreadable = Unreadable sources
deck-inline-data = Element { $element } stores its data inside its options: this deck file is not in the current format
sources-not-sources = This is not an Oku Slides sources archive
sources-unsupported-version = These sources were written by a newer version of Oku Slides: update the app to open them
sources-bad-name = Rejected file name in the sources
sources-missing-deck = The deck is missing from the sources
sources-too-large = The sources in this file are too large to open
sources-too-deep = This deck nests elements too deeply
sources-base-refused = A data file of this deck is damaged or could not be stored

issue-empty-slide-id = empty slide identifier
issue-duplicate-slide-id = duplicate slide identifier
issue-duplicate-element-id = duplicate element identifier
issue-empty-element-id = empty identifier
issue-cell-outside-grid = cell outside the grid
issue-empty-frame = zero-size frame
issue-free-without-frame = free element without a frame
issue-unknown-widget = unknown widget: { $kind }
issue-wrong-category = { $kind } cannot be used here
issue-unknown-param = unknown parameter: { $param }
issue-param-type = invalid value for { $param }
issue-choice-out-of-range = value not allowed for { $param }
issue-slot-rejects = { $kind } is not accepted here
issue-placed-in-flow = element placed with a frame in a laid-out list
issue-unknown-bind = { $param } is linked to an unknown deck setting
issue-slot-too-deep = elements nest too deeply
issue-invalid-style = invalid style value: { $field } ({ $reason ->
        [valign] { op-value-valign }
        [weight] { op-value-weight }
        [out-of-bounds] { op-value-out-of-bounds }
       *[other] { op-value-unreadable }
    })
issue-missing-asset = missing asset: { $asset }
issue-pack-version-mismatch = altered pack version discarded: { $version }
issue-pack-version-missing = pack version missing from the sources: { $version }
issue-pack-pin-mismatch = The embedded pack { $pack } does not match what the deck expects.
issue-pack-tokens-invalid = The embedded pack { $pack } has an invalid component token: { $reason }
issue-pack-kind-mismatch = The embedded pack { $pack } is not of the kind the deck expects (widgets or layouts).
issue-pack-kind-conflict = The pack namespace { $pack } is pinned both as a widget pack and as a layout pack: only one can be used.
issue-pack-requirement-missing = The pack { $pack } needs { $required }, which this deck does not have.
issue-theme-version-mismatch = altered theme version discarded: { $version }
issue-theme-version-missing = theme version missing from the sources: { $version }
issue-theme-pin-mismatch = The embedded theme { $namespace } does not match what the deck expects.
issue-theme-closure = The themes pinned by this deck are not exactly its theme and its parents ({ $namespace }).
issue-usage-line-invalid = usage ledger line { $line } unreadable, discarded
issue-usage-line-forged = usage turn { $turn } recorded twice with different content, one discarded
issue-usage-too-large = usage ledger too large, discarded
issue-usage-unreadable = usage ledger unreadable, discarded
issue-usage-lines-dropped = { $count ->
    [one] { $count } more usage ledger line discarded
   *[other] { $count } more usage ledger lines discarded
}
usage-range-bad-date = “{ $date }” is not a date: use YYYY-MM-DD.
usage-range-reversed = The start date { $since } is after the end date { $until }.
pack-token-entry-invalid = Invalid component token “{ $path }” in the pack manifest.
pack-manifest-json = The pack manifest cannot be read: { $reason }
pack-manifest-order = The pack's item order is invalid at “{ $name }”.
pack-manifest-data-count = The pack holds { $count ->
    [one] { $count } data
   *[other] { $count } data
}, at most { $max }.
pack-manifest-data-base = The pack's data “{ $data }” refers to an external file; a pack's data hold their own cells.
pack-manifest-data-cells = The pack's data hold { $count ->
    [one] { $count } cell
   *[other] { $count } cells
}, at most { $max }.
issue-unsupported-link = unsupported link: { $link }
issue-highlight-zero = highlight colors are numbered from 1
-figure-advice = for a word or a rank, use a title with text, cards or a comparison
issue-key-figure-not-number = Key figure { $where ->
    [item] { $param } ({ $item } / { $column })
    [row] { $param } (data table: { $item } / { $column })
   *[param] { $param }
  }: “{ $value }” is not a number; { -figure-advice }
issue-key-figure-not-number-more = Key figure { $param }: { $count ->
    [one] { $count } more value is not a number, not listed
   *[other] { $count } more values are not numbers, not listed
}
issue-unreadable-element = unreadable element, set aside
issue-slot-repaired = element without a known slot, placed in { $slot }
issue-unreadable-item = unreadable list item, set aside
issue-unreadable-row = unreadable table row, set aside
issue-data-truncated = data “{ $data }” too large, truncated on read and kept read-only
issue-data-name-taken = the data name “{ $data }” is already taken
issue-data-cell-type = data “{ $data }”: column “{ $column }” holds values that are not { $type }
issue-data-too-many = too many data in the deck ({ $count }); not read: { $dropped }
issue-data-base-missing = data “{ $data }”: its base file is missing, kept read-only
issue-data-edits-lost = data “{ $data }”: edits to a replaced table were lost in the merge
issue-data-inline-dropped = Element { $element }: its chart or table data were stored inside its options by an older version; they were removed
issue-data-kind-unknown = data “{ $data }” has an unknown kind “{ $kind }”, perhaps from a newer version; not read
issue-data-query-cycle = data “{ $data }”: its query reads itself back, directly or through other queries; not computed
issue-data-query-missing-input = data “{ $data }”: its query reads “{ $input }”, which is not in the deck; not computed
issue-data-query-invalid = data “{ $data }”: its query is not valid ({ $reason }); not computed
issue-data-query-failed = data “{ $data }”: its query failed ({ $reason }); no result
issue-more = more issues not shown: { $count }
op-data-deck-full = The deck's data would pass their limit: at most { $max } { $what ->
    [row-ids] row ids
    [overlay] edited cells
    [text] bytes of text
   *[data] data
}
op-data-missing = Data “{ $data }” not found
op-data-name-taken = The data name “{ $name }” is already taken
op-data-column-in-use = Column “{ $column }” is shown by { $views }; bind them to other columns first (bind_data with columns)
op-data-in-use = This data is shown by { $views }{ $more ->
    [0] {""}
    [one] {" "}and { $more } more view
   *[other] {" "}and { $more } more views
}; remove them or bind them to another data first
op-data-column-missing = Data “{ $data }” has no column “{ $column }”
op-data-not-view = Parameter “{ $param }” cannot show data: only a chart or table option, or a list, can
op-data-list-nested = Column “{ $column }” of the list is itself a list: a list with a nested list cannot show data and stays edited in place
op-data-list-column = The data has no column “{ $column }” of a suitable type (expected: { $expected ->
    [text-or-date] text or dates
    [bool] true or false
    [number] numbers
   *[text] text
})
op-data-list-inline = List “{ $param }” holds no inline items: bind it to data, then edit it with edit_list
op-data-list-too-large = The inline list is over { $max } items
op-data-truncated = Data “{ $data }” was truncated on read and is read-only; replace its whole table to edit it
op-data-rebind = Element { $subject } already shows other data; use bind_data to change them
op-data-internal = A batch cannot set a table's base or overlay
op-data-batch-too-large = The batch is too large: cell count { $count }, at most { $max }
op-data-inline = Element { $subject } carries its data inside its options; add them as deck data with add_data and bind them with bind_data
op-data-derived = data “{ $data }” is derived from a query: edit its query, not its rows
op-data-source = A data takes either a table or a query (sql), exactly one
op-data-cycle = Data “{ $data }” would read itself back through its queries; remove the loop
op-data-unknown-input = The query reads “{ $name }”, which is no data of the deck
op-data-not-query = Data “{ $data }” is not a query; edit its table with edit_data
op-data-read-by-queries = This data is read by the queries { $queries }{ $shown ->
    [0] {""}
   *[other] {" "}and shown by { $views }
}{ $more ->
    [0] {""}
   *[other] {" "}and { $more } more
}; edit or remove them first
op-data-rename-captured = The query of “{ $reader }” already names one of its own tables “{ $name }”; rename that table in its query (set_query) or choose another name
op-data-name-ambiguous = Several data are named “{ $name }” and queries read that name, so which one they read is unclear; edit those queries first (set_query)
rich-markdown-invalid = Invalid rich text: { $reason ->
    [link] a link address must be written encoded (%20, %28, %29, %5C, %3C)
    [highlight] a highlight color is a number from 0 to 255
   *[size] the text is too long
}
issue-tag-malformed = unreadable tag { $tag }, set aside
issue-tag-unreadable = tag { $tag } names a version this copy of the deck does not have
issue-tag-duplicate = several tags are named “{ $tag }”
issue-tags-dropped = tags dropped unread: { $count }
op-not-a-figure = Key figure { $subject }: “{ $value }” is not a number; { -figure-advice }
op-tag-name = A tag name has 1 to 100 characters, without control characters
op-tag-duplicate = A tag is already named “{ $name }”; choose another name
op-tag-too-many = The deck already has { $max } tags, the most it keeps; remove one first (remove_tag)
op-tag-not-alone = tag_version must be the only op of its batch
op-tag-in-use = The tag “{ $tag }” is read by the queries { $data }{ $more ->
    [0] {""}
   *[other] {" "}and { $more } more
}; edit them first (set_query)
op-tag-stamp-external = A tag_version op cannot give its stamp; the app sets it
op-tag-unstamped = This tag_version op was not prepared by the app, so it has no stamp
op-tag-too-large = The deck's history is too large to tag
op-tag-missing = The deck has no tag “{ $tag }”
op-data-query-unknown-tag = The query reads at the tag “{ $tag }”, which no tag of the deck has
op-data-query-ambiguous-tag = The query reads at the tag “{ $tag }”, and several tags have that name
op-data-query-no-previous = The query reads at PREVIOUS, but the deck has no tag yet
issue-data-query-unknown-tag = data “{ $data }”: its query reads at the tag “{ $tag }”, which the deck lacks; not computed
issue-data-query-ambiguous-tag = data “{ $data }”: its query reads at the tag “{ $tag }”, which several tags have; not computed
issue-data-query-no-previous = data “{ $data }”: its query reads at PREVIOUS, but the deck has no tag; not computed
issue-unreadable-slide = unreadable slide, set aside
issue-unreadable-field = unreadable deck field { $field }, reset
issue-knowledge-unreadable = unreadable knowledge entry { $id }, set aside
issue-knowledge-entries-dropped = knowledge entries dropped unread: { $count } ({ $cause ->
        [files] too many files to read
        [file-bytes] a file too large to read
        [total-bytes] bundle too large to read
       *[unreadable] more unreadable entries
    })
issue-knowledge-over-limit = knowledge bundle past a limit: { $limit ->
        [knowledge-reason-too-many-files] { knowledge-reason-too-many-files }
        [knowledge-reason-file-too-large] { knowledge-reason-file-too-large }
       *[knowledge-reason-total-too-large] { knowledge-reason-total-too-large }
    } (files past it: { $count }, first { $id }); every file is kept; only deleting files brings the bundle back under (writes and edits are refused until then)
issue-knowledge-path-invalid = knowledge file { $id } moved to /recovered: { $reason ->
        [knowledge-path-empty] { knowledge-path-empty }
        [knowledge-path-not-absolute] { knowledge-path-not-absolute }
        [knowledge-path-bad-segment] { knowledge-path-bad-segment }
        [knowledge-path-dot-segment] { knowledge-path-dot-segment }
        [knowledge-path-reserved] { knowledge-path-reserved }
        [knowledge-path-too-deep] { knowledge-path-too-deep }
        [knowledge-path-too-long] { knowledge-path-too-long }
       *[knowledge-path-not-markdown] { knowledge-path-not-markdown }
    }
issue-knowledge-path-collision = several knowledge files were at { $path }: the others were renamed
issue-knowledge-invalid = knowledge file { $path } is invalid: { $reason ->
        [knowledge-frontmatter-missing] { knowledge-frontmatter-missing }
        [knowledge-frontmatter-unterminated] { knowledge-frontmatter-unterminated }
        [knowledge-frontmatter-too-large] { knowledge-frontmatter-too-large }
        [knowledge-frontmatter-not-yaml] { knowledge-frontmatter-not-yaml }
        [knowledge-frontmatter-not-mapping] { knowledge-frontmatter-not-mapping }
        [knowledge-frontmatter-duplicate-key] { knowledge-frontmatter-duplicate-key }
        [knowledge-frontmatter-alias] { knowledge-frontmatter-alias }
        [knowledge-frontmatter-tag] { knowledge-frontmatter-tag }
        [knowledge-frontmatter-too-deep] { knowledge-frontmatter-too-deep }
        [knowledge-frontmatter-after-document-end] { knowledge-frontmatter-after-document-end }
        [knowledge-frontmatter-flow-mapping] { knowledge-frontmatter-flow-mapping }
        [knowledge-frontmatter-type-missing] { knowledge-frontmatter-type-missing }
        [knowledge-frontmatter-bad-timestamp] { knowledge-frontmatter-bad-timestamp }
       *[knowledge-frontmatter-not-allowed] { knowledge-frontmatter-not-allowed }
    }
issue-knowledge-link-broken = knowledge file { $path } links to { $target }, which is not in the bundle{ $reason ->
        [not-image] {" "}(not an image)
        [asset-missing] {" "}(asset missing from the deck)
       *[missing] {""}
    }
op-invalid-chart = Chart { $subject }: { $reason }
op-invalid-table = Table { $subject }: { $reason }

replica-corrupted = The presentation history in this file is damaged
replica-too-large = The presentation history in this file is too large to open
replica-write = The presentation history could not be updated
replica-unrelated = These two presentations do not share a common origin
replica-unsupported-version = This presentation uses a deck format this version of Oku Slides cannot read
replica-newer-version = This presentation was made with a newer version of Oku Slides: update the app to open it.
replica-too-deep = This presentation cannot be saved: removed elements are nested too deeply in its history. Undo your last moves, then save again.

widget-unreadable = The widget declarations could not be read
widget-fault-empty-name = Widget { $widget }: a widget or parameter has no name
widget-fault-duplicate-widget = Widget { $widget } is declared twice
widget-fault-duplicate-param = Widget { $widget } declares the same parameter twice
widget-fault-empty-choice = Widget { $widget }: a choice has no values
widget-fault-default-not-in-choice = Widget { $widget }: a choice default is not one of its values
widget-fault-default-wrong-type = Widget { $widget }: a default value does not match its parameter type
widget-fault-bind-not-plain = Widget { $widget }: only plain text parameters can be bound to the deck
widget-fault-unknown-slot-kind = Widget { $widget }: a slot accepts an unknown element widget
widget-fault-empty-list = Widget { $widget }: a list needs at least one column
widget-fault-column-type = Widget { $widget }: a list column can be plain, rich, number, flag, choice or asset (or a nested p.list, one level); for free content per item, use p.slot with a child widget
widget-fault-reserved-name = Widget { $widget }: reserved name: id, kind, or a name containing /
widget-fault-list-bounds = Widget { $widget }: a list max is below its min
widget-fault-list-default-too-large = Widget { $widget }: a list default exceeds the list size limits
widget-fault-list-depth = Widget { $widget }: a nested list cannot itself contain a list column; lists nest one level only
widget-fault-list-default-below-min = Widget { $widget }: a nested list default has fewer items than its minimum
widget-fault-slide-sizing = Widget { $widget } is a slide: only element widgets declare grow or typography
widget-fault-pack-category = Widget { $widget } does not match its pack: layout packs hold slide widgets, widget packs hold element widgets
widget-fault-unqualified = Widget { $widget } has no pack namespace
widget-fault-too-long = Widget { $widget }: a name, label, value, description or list exceeds its limit
widget-fault-figure-not-plain = Widget { $widget }: only an unbound plain text parameter, top-level or a column of a list that is not nested, can be a key figure
widget-fault-figure-default = Widget { $widget }: the default of a key figure must be a number
issue-empty-item-id = list { $param } has an item without identifier
issue-duplicate-item-id = list { $param } has a duplicate item identifier
issue-invalid-item-id = list { $param } has an item identifier containing a slash
issue-list-bounds = list { $param } has too few or too many items
issue-view-truncated = { $element } shows only part of its data ({ $what ->
    [rows] rows
   *[columns] columns
}: { $shown } of { $total })
issue-render-budget = { $element } is not drawn: the deck's views read more data than a render allows
issue-data-missing = { $element } names the data “{ $data }”, which is not in the deck
issue-view-column-missing = { $element } reads the column “{ $column }”, which its data does not have
issue-view-unreadable = { $element } is not drawn: its options cannot be read
issue-chart-row-color-stale = { $element } cannot be drawn: its series rowColors names the row “{ $id }”, which its data no longer has (stale keys: { $count }); remove them from rowColors, or read the row ids with data_read
issue-list-cut = { $element } lists only part of its data (rows: { $shown } of { $rows })
issue-list-cell-invalid = { $element } leaves out the field “{ $column }” in { $count ->
    [one] { $count } row
   *[other] { $count } rows
} (first: { $row }): its cells do not fit that field
issue-list-pending = { $element } waits for its data to be read: its items appear after the next render
issue-list-inline-kept = List “{ $param }” could not be turned into data: it keeps its own items, shown read-only
issue-list-lift-column-kept = List “{ $param }” has a column “{ $column }” its widget no longer has: kept in its data
issue-list-lift-column-text = List “{ $param }”: values of “{ $column }” that do not fit the field were kept as text in “{ $kept }”
issue-list-lift-ids-redrawn = List “{ $param }”: { $count ->
    [one] { $count } item id was
   *[other] { $count } item ids were
} replaced
op-replica-full = The deck's history is nearly { $max } MiB, the most it can reopen: remove content before adding more.
issue-chart-annotation-stale = { $element } cannot be drawn: its series annotations name the row “{ $id }”, which its data no longer has (stale keys: { $count }); remove them, or read the row ids with data_read
