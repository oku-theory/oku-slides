# ui — agent rules

## Invariants

- Apply editor text edits as a minimal replacement (minimalChange) so CodeMirror never rewrites the whole document. (plan:2026-09-26-editeur-markdown)
- Do not end text editing on blur when document.hasFocus() is false; another window or app took focus. (spec:2026-10-09-agent-detachable-design)
- Route every visible UI string and ARIA label through t() with Fluent keys; never hardcode text, except in the dev-only playbook page (ui/playbook.html, ui/src/playbook), which keeps English literals and never ships; text sent to the host or compared with raw values uses tPlain, since t() isolates string arguments. (t-44, spec:2026-10-30-playbook-a2ui-design, t-1380)
- Ignore quick keys on editable targets, with modifiers, on repeat, during IME composition, or when already handled. (plan:2026-09-26-agent-vocal)
- Build modals on useModalFrame (sole FOCUSABLE, ARMING_MS), agent boxes as non-modal AgentPopover next to their opener (the user-opened deck packs box and theme picker go to the deck side panel's Packs and Themes tabs instead), confirmations on useConfirm and its ConfirmDialog, right-click menus on ContextMenu (it takes the focus itself when every entry is disabled, so Escape still closes it); confirmations take no Enter or digits and ignore input for 500 ms, and a danger confirmation's button shows its verb; window.confirm stays only in merge.ts's browser fallbacks for Tauri's three-button dialogs. (plan:2026-09-26-agent-vocal, t-692, t-1157, t-1254, t-1250, t-997, t-1506, t-1537, t-1540)
- Route every agent surface somewhere visible; anything that cannot be placed falls back to the thread. A theme tab shows its thread and composer below its theme panel, so a host-prefilled draft and its turn's questions show. (plan:2026-09-26-agent-vocal, t-1277)
- Validate every agent-link message with zod and drop invalid ones without logging; they may hold dictated text. Never log utterance text in the page or send it from there; hands-free reports context and shows a fixed status. (spec:2026-10-09-agent-detachable-design, plan:2026-11-01-lot-m-hands-free)
- Send draft updates one at a time tagged with the view origin, and ignore echoes of the view's own sends. (spec:2026-10-09-agent-detachable-design)
- Debounce draft typing by 300 ms but send dictation, Send, Discard and open at once; flush it before attaching or closing the agent window. (plan:2026-10-09-agent-detachable, t-701)
- Never switch a mounted AgentPanel between driver and follower mode; mount one panel per tab and window. (plan:2026-10-09-agent-detachable)
- Match shortcut letters by key (layout-aware) and digits by physical code, so AZERTY works. (spec:2026-09-26-onglets-fenetres-design)
- Ignore any WorkspaceView older than the last applied generation; command replies can arrive after newer events. (t-159)
- Defer agent focus during text editing, apply only the last one when editing ends, and ignore unknown ids. (plan:2026-10-09-tickets-debloques-t598, t-210)
- textToParagraphs must keep the existing paragraph, with its formatting, for any line whose text did not change. (plan:2026-09-27-markdown-lezer)
- In ListTable, insert a row only after the cell save succeeds, and revert the cell when the core refuses it. (plan:2026-10-04-suivis-listes, t-534)
- Send every widget file write, rename, delete and create through the single useWidgetFiles queue; show widget SVG previews only in an img element, never in object, iframe or dangerouslySetInnerHTML. (plan:2026-10-03-widgets-onglets)
- Send surface actions to the scope of the displayed surface, never to the current selection. (spec:2026-10-03-widgets-agent-a2ui-design)
- Format grid and list numbers with ui/src/table/numbers.ts (deck separators, U+2212 minus, shortest form); parseCell converts only unambiguous decimals, keeping leading-zero codes, hex and exponents as text. (t-655, t-592)
- Bind App callbacks to the App's own tab id; close a tab only through closeTabFlow and a window through closeWindowFlow, also after the agent's close event, whose decision the page redeems from the host and uses only to answer a discard question while the tab's dirty revision is unchanged; both run the bounded close guards first, refuse on a first timeout (a second within 30 s asks) and decide a tab's kind and read-only state from its live snapshot when read, never from an error kind; a host quit-requested runs every registered guard (runAllCloseGuards, the agent window its draft flush) within the host's bound, asks nothing, and always answers quit_ready. (plan:2026-10-25-onglets-pack-theme-lot3-pack-tabs, t-1377, plan:2026-11-01-lot-m-hands-free)
- After removing the current slide, select a neighbour and never fetch a slide id absent from the snapshot. (t-61)
- Treat Backspace like Delete in delete-key handlers so behaviour matches App on macOS. (t-420)
- Import a2ui.css after styles.css and before glass.css so the glass theme can override cards. (plan:2026-10-03-agent-a2ui)
- Keep one MessageProcessor per A2UI surface and feed it new messages instead of rebuilding it. (t-221)
- Choose an element's own panel from snapshot.host_params, never its kind. Edit chart and table data only through the data pane's host-data surface, sending DataEdit, never a patch. (plan:2026-10-18-packs-lot2-base, t-1119, t-1502)
- Take base and essentiel kinds in UI code only from ui/src/builtinKinds.ts, never as literals; build the add grid from Snapshot.add_packs and accepted kinds from free_slots. (plan:2026-10-19-packs-lot3-essentiel, plan:2026-10-23-packs-lot5-ui)
- Build buttons, icon toggles, selects and labelled fields with ui/src/primitives.tsx, shared with the A2UI catalog; no hand-written .btn or select.select. (t-982)
- Open dictation and agent settings only via agent.showSettings; the UI draws no settings form. (t-1144)

## Pitfalls

- Never call crypto.randomUUID in ui/src, it throws outside secure contexts; use randomId from randomId.ts. (plan:2026-10-09-suivis-t678-t733, t-695)
- Make every UI effect survive mount, unmount, then mount again, because main.tsx enables React StrictMode. (spec:2026-09-26-editeur-markdown-design)
- Send Content-Type application/json with every POST to oku-slides serve; its anti-CSRF guard rejects others. (plan:2026-09-26-agent-vocal)
- Do not capture Escape in Dictation for the agent; App decides via escapeAction, deselecting before cancelling a turn; in a presentation an active push-to-talk takes Escape first, through dictationActive. (plan:2026-09-26-agent-vocal, t-998)
- Fall back from `ui.widget` only against statuses of the current revision; a just-created or agent-written item waits for them. (plan:2026-10-03-widgets-onglets)
- In CodeMirror, call EditorView.requestMeasure when the hidden code editor shows again, and set the cursor colour explicitly (black is invisible on dark themes). (plan:2026-10-03-widgets-onglets, t-460, t-1157)
- Do not rely on tsc -b to typecheck test files; ui/tsconfig.json excludes them and bun test only strips types, so they are never typechecked. (plan:2026-10-08-widget-tableau)
- Never free an A2UI surface in an effect cleanup; it cannot know whether the next message list extends the old one. (plan:2026-10-03-agent-a2ui, t-291)
- Implement in-app drags with pointer events and draggable={false} images, never HTML5 drag; OS file drops reach the page (t-1846), taken only by the draft and the stage (images, `add_images`); guardFileDrops refuses every other drag (files, links, rich HTML without text/plain) so none navigates the window; a field takes only plain text (text/plain, no files): an input or textarea through the engine, a CodeMirror block only through CodeMirror (a drop it leaves is refused, a file drop on it prevented before it reads the file, an image still going to the stage around it). Pre-check attachments and placed images (picker, paste, drop) against Snapshot.attach_limits (names cut to 255 characters), the host being the authority; a placed image over them is shrunk in a canvas (shrinkImages, largest first), an animated one refused, never flattened. (t-819, t-1758, t-1760, t-1846, t-1861, t-1862, t-1881, t-1883)

## Testing

- Never pass an async predicate to page.waitForFunction; it resolves at once, so poll from Node instead. (t-570)
- Read widget preview SVGs in e2e with widgetPreviewSvg; each new preview revokes the old blob URL. (t-1087)

## Settled decisions

- Parse rewrite text with textToParagraphs and external paste or dictation with literalToParagraphs, never on the server. (spec:2026-09-27-agent-onglets-design, t-162)
- Keep the main menu to present, open, check for updates (app only), help, About (version and changelog) and new widget pack, layout pack and theme (decks and packs; themes only the theme), with no save action (changes autosave after 1.5 s, new decks to a default folder); every other app action goes through an agent tool; the knowledge base opens from the deck side panel's rail. (t-988, t-257, t-1170, t-1236, t-1157, t-1789, t-1936)
- Show shortcuts as Cmd on macOS and as Ctrl, Shift, Alt elsewhere, in help and menus. (t-493)
- Use CodeMirror standardKeymap, never defaultKeymap, whose commands are meant for code editors. (spec:2026-09-26-editeur-markdown-design)
- Keep ListTable fully controlled: hold no local data except the draft of the cell being edited. (spec:2026-10-04-parametre-liste-design)
- Let unsaved keystrokes win over agent writes; an untouched field editor adopts them, a replacing commit warns; agent widget deletion discards them. (spec:2026-10-03-widgets-agent-a2ui-design, t-130)
- After a refused cut-paste move, paste a renewed-id copy only if the element is gone from its source slide; keep the copied element in the host for every window (SetClip, each window ignores its own clip echo) and the cut per tab, so another tab carries its assets and copies. (plan:2026-10-10-deck-en-arbre, t-1178, t-1182)
- Derive editor spans and runs from the single lezer markdown parse in markdown.ts; no hand-written parser. (spec:2026-09-26-editeur-markdown-design, t-183)
- Read the number language with useNumberLang from NumberLangContext; never thread a numberLang prop through panels. (plan:2026-10-09-finitions-ids)
