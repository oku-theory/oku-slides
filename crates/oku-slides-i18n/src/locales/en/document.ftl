pdf-unreadable = Unreadable PDF
pdf-unsupported-version = This PDF was written by a newer version of Oku Slides
pdf-corrupted = The sources in this PDF are damaged
pdf-write = The PDF could not be written

render-compile = The deck could not be rendered
render-pdf = The PDF export failed
render-no-page = This page does not exist
render-setup = The renderer could not start
render-image = The image of the slide could not be produced
render-missing-image = missing image
diagnostic-error = error
diagnostic-warning = warning
diagnostic = { $level } ({ $place }): { $message }
diagnostic-unplaced = { $level }: { $message }
diagnostic-hint = hint: { $hint }
diagnostic-unknown-color = the theme has no color “{ $name }”: it is drawn in ink-muted
diagnostic-recolor-failed = the image cannot be recolored ({ $mode }): it is drawn as it is
render-chart-failed = chart could not be drawn

registry-bad-pack-id = Invalid pack identifier: { $id }
registry-base-pack-broken = The built-in pack is damaged ({ $file }); reinstall the app.
registry-duplicate-pack = Two packs of the presentation share { $pack }.
registry-compile = The widgets of the pack could not be compiled
registry-missing = The pack does not declare its widgets
render-timeout = Rendering took more than { $seconds } s and was stopped
render-out-of-memory = Rendering needed more than { $mib } MiB of memory and was stopped
render-worker-lost = The rendering process stopped: { $reason }
render-frame = Unreadable message from the rendering process: { $reason }
render-page-too-large = This slide is too large to preview (more than { $mib } MiB, often because of a very large image). It can still be exported as PDF or PNG.
render-stale = The render was replaced; try again
render-pack-disabled = The widgets of pack “{ $pack }” are disabled for this session
render-protocol = The rendering process belongs to another version of Oku Slides; restart the application
render-chart-ink = This dark theme sets no usable color “{ $color }”, so its charts would be unreadable
render-remote = The rendering process could not complete the request: { $reason }
registry-schema-remote = Invalid widget registry: { $message }
probe-not-probed = Not checked yet: the time allowed for the pack's widgets ran out. It will be checked at the next render.
probe-too-many-files = The pack has more than { $max } widget files: this one is not loaded.
probe-too-large = Larger than { $max } KiB: not loaded.

import-unreadable = This presentation could not be read
import-not-a-presentation = This file is not a PowerPoint presentation
import-protected = This presentation is encrypted or in the old .ppt format: save it as .pptx first
import-too-large = This presentation is too large to import
import-output-too-large = The resulting deck would exceed the size allowed for an import
import-no-profiles = The chosen layout packs propose no profile.
import-generated-registry = The layouts generated for this import are not valid.
import-generated-pack = The manifest of the layouts generated for this import cannot be written.
import-plan-refused = The deck built for this import is not valid.
import-loss-list-levels = List levels flattened to one level
import-loss-merged-cells = Merged cells flattened
import-loss-percent-stacked = 100% stacked chart shown as stacked
import-loss-chart-format = Chart number format { $format } not kept
import-loss-run-style = { $effect ->
    [underline] Underline lost
    [strike] Strikethrough lost
    [baseline] Superscript or subscript lost
    [caps] Capitals lost
    [font] Font of a passage replaced by the box font
    [tracking] Letter spacing of a passage replaced by the box spacing
    [weight] Regular passage made bold like the box
    [slant] Upright passage made italic like the box
   *[highlight] Highlight lost
}
import-loss-transform = Rotation, flip or crop lost
import-loss-color-dropped = Color { $color } has no close theme color: theme color used
import-loss-text-truncated = Text shortened to fit the limits
import-loss-table-truncated = Table shortened to fit the limits
import-loss-chart-truncated = Chart data shortened to fit the limits
import-loss-opaque = { $reason ->
    [media] Video or sound not imported (no fallback image)
    [ole] Embedded object not imported (no fallback image)
    [math] Equation not imported (no fallback image)
    [smartart] SmartArt not imported (no fallback image)
   *[unknown] Unsupported object not imported (no fallback image)
}
import-loss-smartart-layout = SmartArt without its drawing: its text is laid out as cards, its diagram layout is lost
import-loss-unsupported-image = Image in { $format } format not imported
import-loss-hidden-slide = Hidden slide imported as visible
import-loss-effects = Shadows, reflections and 3D effects lost
import-loss-series-dropped = A pie chart shows a single series: { $kept } kept, { $dropped } dropped
import-loss-repeated-decor = { $slides ->
   [one] Header or footer “{ $text }” repeated on { $slides } slide left out: the theme draws its own
  *[other] Header or footer “{ $text }” repeated on { $slides } slides left out: the theme draws its own
}
import-loss-no-slot = Content left out: the chosen layout has no place for it
import-loss-moved-to-notes = Text moved to the speaker notes: the cover has no place for it
import-loss-items-dropped = Too many items on the slide: { $dropped } items left out
import-loss-page-fitted = Source page { $width } × { $height } pt is not 16:9: content scaled and centered
import-loss-paragraph-style = Paragraph alignment, line spacing, paragraph spacing or indent changed to the box's
import-loss-shape-style = { $effect ->
    [gradient] Gradient rendered as a solid color
    [picture] Fill picture stretched to the shape's frame
    [dash] Dashed line rendered solid
    [arrow] Line arrowheads not drawn
   *[geometry] Unknown shape rendered as a rectangle
}
import-loss-layout-dropped = Too many layouts for one pack: “{ $layout }” has no widget; its slides use the blank widget and get its decoration as elements
import-loss-decor-truncated = { $omitted ->
    [one] Decoration cut to fit the size of a pack file: { $omitted } item left out
   *[other] Decoration cut to fit the size of a pack file: { $omitted } items left out
}
import-loss-table-style = Table style approximated: its own cell backgrounds, borders, column widths, row heights or text sizes are lost
import-loss-overflow = Element “{ $element }” runs past the edge of the slide
import-loss-empty-data = Table or chart without data: nothing placed
import-reference-unavailable = No visual score: { $cause ->
    [timeout] the reference render took too long
    [memory] the reference render used too much memory
    [pages] the reference render has { $reference ->
        [one] { $reference } page
       *[other] { $reference } pages
    } for { $deck } in the deck
    [missing] LibreOffice (soffice) was not found; set its path in import.soffice
    [refused] LibreOffice was found but cannot run here; set its binary in import.soffice (…/LibreOffice.app/Contents/MacOS/soffice), not a script
   *[failed] the reference renderer could not read the presentation
}
import-region-suspect = Gap set aside, a known error of the reference renderer: { $limit ->
    [autofit] it shrinks text set to fit its box when PowerPoint saved no scale
    [tracking] it draws letter-spaced text wider
    [chart] it draws charts only roughly
    [default_font] it draws text whose font only the presentation defaults name in its fallback font
    [no_substitute] it has no substitute for this font and draws it in another
    [smart_art_style] it draws SmartArt text in its own style
   *[smart_art] it draws SmartArt text too small
}
import-font-substituted = { $family } replaced by { $by }, with matching metrics
import-font-missing = { $family } not found: the text uses { $by }
import-font-restricted = { $family }: its license forbids embedding some of its faces in the deck; text in those styles uses its other faces
import-font-restricted-substituted = { $family } cannot be embedded in the deck (license): replaced by { $by }, with matching metrics
import-font-restricted-missing = { $family } cannot be embedded in the deck (license): the text uses { $by }
import-font-too-large = { $family }: files too large to embed in the deck; the text uses { $by }
import-font-missing-no-fallback = { $family } not found, nor the theme's body font: the text is rendered with the engine's default font
import-font-too-large-no-fallback = { $family }: files too large to embed in the deck, and the theme's body font is not available either: the text is rendered with the engine's default font
import-font-restricted-no-fallback = { $family } cannot be embedded in the deck (license), and the theme's body font is not available either: the text is rendered with the engine's default font
import-warning-effect-ignored = Effect not imported: { $detail }
import-warning-approximated = Approximated: { $detail }
import-warning-unreadable-item = Unreadable item skipped: { $detail }
import-warning-unreadable-part = Unreadable part: { $detail }
import-warning-missing-part = Missing part: { $detail }
import-warning-unsupported-chart = Unsupported chart: { $detail }
import-warning-unsupported-image = Image format not supported: { $detail }
import-warning-oversized-image = Image too large to import (pixel count): { $detail }
import-warning-external-image = Linked image outside the file, not imported: { $detail }
import-warning-unsafe-svg = SVG image cleaned of unsafe content, or dropped: { $detail }
import-warning-unknown-table-style = Unknown table style: { $detail }
import-warning-unsafe-link = Link refused: { $detail }
import-warning-nesting-too-deep = Nesting too deep, cut off: { $detail }
import-warning-font-embedded-unreadable = Embedded font unreadable: { $detail }
import-warning-truncated = Too many warnings: the rest are omitted
render-chart-too-many-values = too many values to draw ({ $count }, at most { $max })

lint-at-slide = slide { $number } ({ $slide })
lint-at-element = slide { $number } ({ $slide }), element { $element }
lint-underfilled = { $at }: its content fills only { $fill }% of the body area; add content, enlarge it or use a sparser layout
lint-empty-body = { $at }: { $kind ->
    [headings] its body holds only heading lines and no content; write the content under them, or remove the slide
   *[empty] its body is empty under the title; write the content the title announces, or remove the slide
}
lint-overflow = { $at }: { $side ->
    [page] spills onto another page; shorten the text or split the slide
    [right] passes the right edge by { $pt } pt; shorten or narrow it
   *[bottom] passes the bottom edge by { $pt } pt; shorten the text or split the slide
}
lint-overlap = { $at }: its text is drawn over { $with } ({ $pct }% of the smaller one); move or resize one of them
lint-placeholder = { $at }: { $field } still holds the placeholder “{ $text }”; write the real text
lint-title-count = { $at }: its title announces { $said }, but no group in its content has that many (the largest has { $shown }); make the title and the slide agree
lint-param-weights-count = { $at }: its { $param } ratio has { $parts ->
    [one] { $parts } part
   *[other] { $parts } parts
    } for { $columns ->
    [one] { $columns } column
   *[other] { $columns } columns
    }, so the columns are drawn equal; pick a ratio of { $columns ->
    [one] { $columns } part
   *[other] { $columns } parts
    }, or equal
lint-param-zero-total = { $at }: the values of { $param } add up to zero, so the element is drawn empty; give at least one segment a value above zero
lint-param-negative-value = { $at }: a value of { $param } is below zero, so the element is drawn empty; use zero or more
lint-param-missing-target = { $at }: progress mode has no { $param }, so the bar is drawn empty; set the value that fills the bar
lint-param-target-not-positive = { $at }: its { $param } is not above zero, so the bar is drawn empty; set a target above zero
lint-param-unknown-endpoint = { $at }: a link of { $param } goes from “{ $from }” to “{ $to }”, but one of these keys belongs to no item, so it is not drawn; use the key of an existing item
lint-param-self-link = { $at }: a link of { $param } goes from “{ $key }” to itself, so it is not drawn; link two different items
lint-param-duplicate-link = { $at }: the link of { $param } from “{ $from }” to “{ $to }” is given twice, so it is drawn once; remove the copy
lint-param-cycle = { $at }: the link of { $param } from “{ $from }” to “{ $to }” closes a loop, so it is not drawn; make the links go one way
lint-param-duplicate-key = { $at }: several items of { $param } have the key “{ $key }”, so only the first is drawn; give each item its own key
lint-param-missing-cells = { $at }: a row of { $param } has { $found ->
    [one] { $found } value
   *[other] { $found } values
    } for { $expected ->
    [one] { $expected } column
   *[other] { $expected } columns
    }, so the missing ones are drawn empty; add the missing values
lint-param-extra-cells = { $at }: a row of { $param } has { $found ->
    [one] { $found } value
   *[other] { $found } values
    } for { $expected ->
    [one] { $expected } column
   *[other] { $expected } columns
    }, so the extra ones are not drawn; remove them
lint-param-several-recommended = { $at }: { $count ->
    [one] { $count } item of { $param } is marked recommended
   *[other] { $count } items of { $param } are marked recommended
    }, so only the first is highlighted; keep just one
lint-param-span-columns = { $at }: its { $param } spans { $span ->
    [one] { $span } column
   *[other] { $span } columns
    } but there { $columns ->
    [one] is only { $columns } column
   *[other] are only { $columns } columns
    }, so the first cell is drawn at single size; add columns, or pick a value that spans one column
lint-unchanged-slides = { $slides }: the render did not change, so nothing the user sees changed; do not report it as done; check that the layout or widget reads what was set (a frame in a flow slot, a param its mode ignores)
lint-unchanged-deck = the deck's look changed but no slide's render did, so nothing the user sees changed; do not report it as done; check that a slide reads what was set (a token no widget uses, a theme already in effect)
lint-unavailable = The write is done, but the slide lint could not run ({ $reason }), so no finding is reported: check the deck with deck_outline before saying it is clean.
lint-reason-stale = the deck's last render did not complete
lint-review-unavailable = The deck review could not run ({ $reason }), so nothing is known about the deck's warnings: check the deck with deck_outline before saying it is clean.
review-text-gone = Removed from the deck and not asked for: { $tokens }. Check that this was intended.
review-text-gone-more = Removed from the deck and not asked for: { $tokens } and { $more } more. Check that this was intended.
review-text-stale = “{ $old }” became “{ $new }” on { $done }, but the old wording is still on { $left }. Apply the change there too if the request covers it.
review-list-more = { $list } and { $more } more
lint-count-2 = two
lint-count-3 = three
lint-count-4 = four
lint-count-5 = five
lint-count-6 = six
lint-count-7 = seven
lint-count-8 = eight
lint-count-9 = nine
lint-count-10 = ten
lint-count-measures = years, year, months, month, weeks, week, days, day, hours, hour, minutes, minute, seconds, million, millions, billion, billions, thousand, thousands, hundred, percent, times, k, m, bn, kg, km, gb, tb, mb, usd, eur, gbp, dollars, euros, pounds, january, february, march, april, may, june, july, august, september, october, november, december, jan, feb, mar, apr, jun, jul, aug, sep, sept, oct, nov, dec, am, pm
lint-count-labels = step, phase, part, chapter, page, slide, section, stage, level, round, version, day, week, year, quarter, q, no, nr, of, module, lesson, unit, appendix, figure, table, item, number
lint-count-ranks = top, best, worst
lint-param-short-trend = { $at }: a trend in { $param } has one number, so no sparkline is drawn; give at least two numbers, or remove it
lint-param-gauge-range = { $at }: a gauge of { $param } has a maximum not above its minimum, so only its track is drawn; set a maximum above the minimum
