# Changelog

All notable changes to Oku Slides are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [13.8.0] - 2026-12-17

### Added

- *(typst,render,session)* editorial and nocturne themes, essentiel layout variants (t-2187, t-2201, t-2202, t-2203, t-2204, t-2205, t-2206)
- *(mcp)* slide_doctor, a visual rubric review of rendered slides (t-2186, t-2197, t-2198, t-2199, t-2200)
- *(agent,session,core,replay)* in-loop fulfilment judge on a fast model (t-2183)
- *(agent)* make the slide doctor a mandatory review step (t-2249)

### Fixed

- *(session)* text checks skip removed slides, index the deck text once (t-2195)
- *(render)* read empty bodies through widget schemas (t-2192, t-2193)
- *(ui)* bump vite to 7.3.8 for GHSA-p4f5-76q4-ffq7 (t-2250)
- *(agent,core,replay)* keep future judge outcomes, cancel during the judge, uniform failed-turn usage (t-2242, t-2243, t-2244, t-2245)
- *(session)* rebase the turn text on merges, tighten acronym leads (t-2247)

### Documentation

- *(readme)* configuration section, agents, judges and prompt tuning (t-2233)
- *(agent)* size nested widget parts to their text, center title-only covers (t-2234)
- *(readme)* describe the landed fulfilment judge (t-2233)
- *(readme)* link the fulfilment judge spec (t-2233)

### Other

- merge origin/main, release v13.7.0 (t-2233)
- *(ui)* make autosave and close-guard timing tests deterministic (t-2248)

## [13.7.0] - 2026-12-15

### Added

- *(typst,chart,session)* stat sparklines, base/gauge and chart annotations (t-2189, t-2207, t-2208, t-2209, t-2210)
- *(base)* more space in stat, under the value and between its lines (t-2232)
- *(session)* quote the request in the deck review only for several items (t-2194)
- *(render,mcp,session)* images beyond icons, framing, recolor, bundled illustrations and photo bank (t-2188, t-2211, t-2212, t-2213, t-2214, t-2215, t-2216, t-2217)

### Other

- bump install-action past the missing unzip on Windows (t-2231)

## [13.6.0] - 2026-12-14

### Added

- *(packs)* base widgets for judge fidelity: stat, callout, bar, flow, compare, device, stack grids (t-2043)
- *(replay)* replay train --resume reuses finished judged runs (t-2123)
- *(replay)* keep train gains past the standard error of judged noise (t-2135)
- *(mcp)* write tool descriptions explain the unchanged, warnings and slides reply keys (t-2098)
- *(session)* slide numbering lists the slides around the focus, not the first 60 (t-2097)
- *(lint)* lint on demand, cheaper write marks, errors apart from advisories, title_count rankings (t-2012, t-2011, t-2009, t-2038)
- *(typst,session)* base colors accent-text, positive and negative in every theme (t-2184)
- *(lint)* report content slides left with an empty or heading-only body (t-2179)
- *(session,mcp)* answer a library left behind its built-in, for the theme and the agent (t-2170, t-2171, t-2172)
- *(session)* review carries the request and checks vanished and stale text (t-2178, t-2180, t-2181)
- *(base,papier)* stat figures fill their region, in the accent (t-2190)

### Fixed

- *(render)* render timeouts count CPU time and errors keep their cause (t-2122)
- *(render)* lint widget params on the bound lists the render resolved (t-2129)
- *(packs)* base/stack no longer calls clear-body-fill, in a new base version (t-2091)
- *(replay)* localize the reasons replay train --resume refuses a training for (t-2132)
- *(ci)* bump serde_json past RUSTSEC-2026-0649/0650/0659 and split serve_tests (t-2140)
- *(packs)* base/flow routes touching links apart; base widget tests no longer vacuous (t-2141)
- *(i18n)* ar and zh-Hant lint-unchanged lines use each locale's own terms (t-2099)
- *(packs)* device draws a pictogram when empty; lint reads bound placeholders; short base guide lines (t-2130)
- *(widgets)* base widget debts: data guard saves only touched slides, stable lint order, plural Fluent, shared base helpers (t-2143)
- *(session)* a write after a failed undo render is never reported unchanged (t-2096)
- *(replay)* adopt the library's pack and theme versions by default, --keep-pins freezes them (t-2065)
- *(core)* validate reports a stored key figure that is not a number (t-2007, t-2036)
- *(render,cli)* Essentiel chrome contrast, cover title descenders, CLI render loads pinned packs (t-2014, t-2142, t-2013)
- *(session,typst)* accent-soft base color; refuse agent widgets naming a theme-only color (t-2163)
- *(session)* offer the built-in to a library left behind it (t-2162)
- *(base,essentiel)* tone palettes for painted slides (t-2142, t-2159, t-2160)
- *(typst,ui)* Papier names its display font as Typst reads it, no more unknown font warnings (t-2196)
- *(e2e)* 020 expects the 18 base widgets; e2e config names agent.simple/complex (t-2229)
- *(typst,session)* Pro rule a step darker than surface (t-2218)

### Performance

- *(mcp)* trim apply's schema and give the agent a compact slide view (t-1995, t-1996)

### Other

- *(render-worker)* bound worker memory across differing renders (t-2092)
- *(session)* bound scenario deadlocks by CPU time, not wall time (t-2134)
- bump release-plz/action from 0.5.148 to 0.5.149 in the actions group (#39)

## [13.5.0] - 2026-12-06

### Added

- *(agent)* list the agent's models when the box opens, before any message (t-1957)
- *(agent)* tune the design rules on a client-deck backtest with Sonnet (t-1956)
- *(typst)* soft-shadow helper for smooth shadows and glows (t-1962)
- *(core)* refuse a key figure whose value is not a number (t-1972)
- *(replay)* show the judge contents and chapter slides as context (t-1991)
- *(typst)* themes fill the slide by default (t-1970)
- *(render)* deterministic slide lint in write replies and replay (t-1971)
- *(agent)* one deck-wide review at the end of a changing turn (t-1974)
- *(typst)* base timeline, process, team and before/after widgets (t-1975)
- *(render)* warn when a slide title announces a count its body does not show (t-1977)
- *(agent)* route each turn to a simple or a complex agent target (t-1997)
- *(replay)* adopt pack and theme updates at the start checkpoint with --update-packs (t-2053)
- *(agent)* one ACP session per routed target, never a model switch (t-2066)
- *(session)* write replies say when nothing rendered changed and restate slide numbers (t-2041)

### Fixed

- *(chart)* say the row-id list separator and truncation in Fluent (t-1958)
- *(core)* report rowColors keys a chart's data rows no longer have (t-1959)
- *(agent)* recall of unchanged agent models no longer bumps the voice revision (t-2026)
- *(ui)* raise the dompurify override to ^3.5.0 (t-2040)
- *(agent)* give up a simple target that fails to start until restart (t-2042)
- *(session)* offer built-in updates to pins several releases old (t-2085)
- *(render)* settle stretched card layouts and evict the memo cache (t-2090)

### Performance

- *(mcp)* show_variants names apply's ops instead of repeating their schema (t-1976)

### Documentation

- *(agent)* a computed table of contents needs no upkeep (t-1973)
- *(replay)* the training base run reaches the step before the holdout (t-2039)

### Other

- *(replay)* the smoke agent offers the models a run asks for (t-2008)

## [13.4.0] - 2026-12-04

### Added

- *(agent)* ask who the deck is for, paint the rhythm, show the data (t-1949)
- *(agent)* list the agent's models before its first reply (t-1955)

### Fixed

- *(chart)* check rowColors of a bound chart against its data rows (t-1954)
- *(chart)* group thousands with a space the chart font draws (t-1953)

### Documentation

- *(agents)* procedure to tune instruction overrides with replay train (t-1960)

## [13.3.0] - 2026-12-02

### Added

- *(ui,session)* shrink placed images, keep drops on fields plain, take back failed-apply assets (t-1881, t-1882, t-1883)
- *(core,session,cli)* converging, tolerant lifts of inline lists at open, pin change and CLI (t-1850, t-1851, t-1852, t-1853, t-1854, t-1856, t-1858, t-1889, t-1890, t-1891, t-1892, t-1893, t-1894)
- *(replay)* replay, judge, compare and train on prompt scenarios (t-1898, t-1909, t-1910, t-1911, t-1912, t-1913, t-1914, t-1915, t-1916, t-1917)
- *(ui,session,cli)* data canvas, the deck's data lineage in its own tab (t-1899)
- *(ui,session)* data canvas opens as a tab after its deck and wears its theme (t-1933)
- *(ui)* knowledge base opens from the side panel rail, not the main menu (t-1936)
- *(ui)* icon-only data canvas button, an icon on every menu entry (t-1935)
- *(ui)* side panel rail stacks its icons at its foot (t-1941)
- *(agent)* fill the canvas and match the form to the content in design.md (t-1946)
- *(agent)* drop card-first forms, show when and how to write a widget (t-1947)
- *(chart)* group numbers by deck language, emphasize bars, name the unit (t-1952)
- *(base)* add base/icon, a curated Lucide pictogram in a theme color (t-1950)
- *(essentiel)* paint content and chapter slides dark or accent (t-1951)

### Fixed

- *(core)* write a whole style weight as an integer, refuse a fractional one (t-1927)
- *(core)* report a lost data edit on the second of two sequential merges (t-1895)
- *(i18n)* CJK replay strings keep numbers on their classifier (t-1940)
- *(core,session)* a table switches to any data from its picker (t-1937)
- *(ui,i18n,session)* inserting a table or chart on an old Base no longer throws (t-1943)
- *(replay)* list the evidence files in the optimizer prompt (t-1944)

### Documentation

- *(mcp)* state the data name rule and where row and column ids come from (t-1938)

### Other

- ignore the local /data/ directory (t-1897)
- *(ui)* permission quick keys expect the option kind (t-1942)
- *(ui)* bump ws to 8.23.0 so bun audit passes (t-1928)

## [13.2.0] - 2026-11-30

### Added

- *(ui,session)* drop or paste an image on a slide as an image widget (t-1861, t-1862)
- *(agent,ui)* knowledge receipts and sent documents (t-1792, t-1831, t-1832, t-1833, t-1834)
- *(agent,session,render,mcp,platform)* frame the agent: omp preset, undrawn charts, chart examples, instruction overrides (t-1863, t-1864, t-1865, t-1866, t-1867)
- *(session,ui)* deck warnings menu and refused list cells (t-1855, t-1857, t-1859, t-1868, t-1869, t-1870, t-1871, t-1872, t-1873)
- *(core,session,cli)* open and upgrade decks written by app v12 or later (t-1875, t-1876, t-1877, t-1878, t-1879, t-1880)

## [13.1.1] - 2026-11-29

### Fixed

- *(session,cli)* tag follow-ups: plan once per revision, tag bases notice, faults at a tag (t-1847, t-1848, t-1849)

## [13.1.0] - 2026-11-29

### Added

- *(chart)* waterfall colors by kind and by row (t-1840)
- *(session)* send the approved /brief.md text in the agent's knowledge block (t-1860)

## [13.0.1] - 2026-11-29

### Fixed

- *(ui)* attach files to an empty draft, and by drop in the app (t-1846)

## [13.0.0] - 2026-11-29

### Added

- *(session)* approve deck knowledge before the agent reads it (t-1728)
- *(core)* [**breaking**] data entities, phase 1 (t-1690)
- *(knowledge)* [**breaking**] attach documents and import them into deck knowledge (t-1728)
- [**breaking**] remove the local fallback agent and Apple dictation (t-1791)
- *(data)* [**breaking**] query data computed by SQL in the render worker (t-1770, t-1771, t-1772, t-1773, t-1774, t-1775, t-1776, t-1777, t-1778, t-1779, t-1780, t-1793)
- *(knowledge)* read-only knowledge tab for each deck (t-1728, t-1790)
- *(knowledge)* export the knowledge base as an OKF bundle and check it from the CLI (t-1728)
- *(data)* deck version tags and AT (VERSION => …) in queries (t-1797)
- *(agent)* record each turn's substance in the deck knowledge base (t-1836)
- *(ui)* knowledge tab on the desk, the shown file on a sheet (t-1839)

### Fixed

- *(platform)* gc skips lease writes in flight (t-1782)
- *(data)* phase 1 follow-ups: compaction, apply cap, data routing (t-1764, t-1765, t-1766, t-1767, t-1768, t-1769)
- *(session)* compute a query again when its worker is lost (t-1794)
- *(agent)* play an instruction sent during a failed turn (t-1823)
- *(render-worker)* import open_base only in its unix test (t-1838)

### Performance

- *(mcp)* one shared HTTP client for MCP callers (t-1796)

### Documentation

- remove the local agent and Apple dictation plans and specs (t-1791)
- *(data)* phase 3 plan, tags and AT (VERSION => …) (t-1797)
- *(data)* phase 1b plan, pack list params as data views (t-1808)
- *(knowledge)* plan knowledge receipts and sent documents (t-1792)

### Other

- *(cli)* start serve on port 0 and drain its stdout (t-1821)
- *(session)* render timeout of 2 s in issue_1040 tests (t-1822)
- *(agent)* await tune's availability and the witness's (t-1824)
- *(cli)* move the dev-server tests into tests/serve.rs (t-1835)

## [12.3.0] - 2026-11-25

### Added

- *(knowledge)* agent read tools and index for the deck knowledge base (t-1739)

### Fixed

- *(session)* strip omp's project config from the agent work dir (t-1741)

## [12.2.0] - 2026-11-25

### Added

- *(platform)* add omp as a default ACP agent preset (t-1741)

## [12.1.0] - 2026-11-25

### Added

- *(ui)* finishing a dictation by hand sends it to the agent (t-1719)

### Fixed

- *(deps)* require url 2.5.9 in the workspace manifest (t-1729)

## [12.0.0] - 2026-11-25

### Added

- *(core)* [**breaking**] deck knowledge base in Open Knowledge Format, lot 1 (t-1721)
- *(agent)* slide-design instructions for deck tabs (t-1720)

### Fixed

- *(ci)* patch RustSec advisories, split convergence test under 1000 lines (t-1740)

## [11.0.0] - 2026-11-20

### Added

- *(stt)* [**breaking**] Parakeet replaces Whisper for local dictation (t-1663)

## [10.3.1] - 2026-11-15

### Documentation

- *(agents)* trim root AGENTS.md, move details to docs/agents (t-1662)

## [10.3.0] - 2026-11-12

### Added

- *(session,ui)* inset pack cards, theme section in a card (t-1537)
- *(ui)* flat pack cards, wider gap between them (t-1537)
- *(session,ui)* airier side panel, no theme picker close button (t-1537)
- *(ui)* side panel fold button at the rail's foot, sliders inspector icon (t-1541)
- *(session,ui)* one rhythm for the side panel's packs, themes and inspector (t-1537)
- *(ui)* inspector Data button styled like the packs' Open pill (t-1537)
- *(ui)* flat agent conversation cards, like the side panel (t-1542)
- *(ui)* data pane without outer frame or shadow (t-1543)
- *(ui)* magnifying glass inspector tab icon (t-1541)
- *(session,ui)* resizable, maximizable data pane under the stage (t-1553)

### Fixed

- *(ui)* no side panel fold when switching to packs or themes (t-1537)

### Documentation

- present Oku Slides on GitHub, dual MIT/Apache license (t-1563)
- local agent wording not tied to the Mac (t-1563)
- workspace screenshot in the README (t-1563)
- Oku Slides presentation deck (t-1563)

### Other

- bump the actions group with 2 updates (#19)

## [10.2.0] - 2026-11-10

### Added

- *(session,ui)* unframed, airier side panel without a packs close button (t-1537)

## [10.1.0] - 2026-11-10

### Added

- *(stt,session,agent,mcp,ui,app)* talk over Oku on macOS, locked-down agent window, sources budget (t-1469, t-1472, t-1491, t-1498, t-1500, t-1513)
- *(ui,i18n)* deck side panel with packs and inspector tabs (t-1537)
- *(mcp,ui)* picking a theme closes the theme picker (t-1539)
- *(ui)* theme picker in the deck side panel, beside the packs (t-1540)

### Documentation

- *(import)* write the generated champ comments in English (t-909)

### Other

- *(import)* calibrate the hi-fi import on an Apache/MIT pptx corpus (t-909, t-958)

## [10.0.1] - 2026-11-05

### Other

- bump Swatinem/rust-cache from 2.9.2 to 2.9.3 in the actions group
- *(render-worker)* widen three timing budgets for Windows runners (t-1528)

## [10.0.0] - 2026-11-05

### Added

- *(stt,i18n,session,mcp,agent,ui,app)* [**breaking**] hands-free voice control, lots 2 to 8 (t-996, t-997, t-998, t-999, t-1000, t-1001, t-1002)

### Fixed

- *(ci)* pin tauri-action back to v0 for draft release signing (t-1511)
- *(ci)* ignore RUSTSEC-2026-0429, zip 2.4.2 never runs (t-1512)
- *(chart)* automatic value scale like PowerPoint and LibreOffice (t-1493)
- *(chart)* inset the plot area by 2 % like LibreOffice (t-1514)

### Changed

- *(ui)* split api.ts by concept (t-1501)

### Documentation

- *(agents)* keep the root AGENTS.md within 130 lines (t-1511)

### Other

- *(render-worker)* pin worker.sb's network denial for remote hosts (t-1499)
- *(chart)* waterfall under 0.5 labels each tick once (t-1515)
- pin the Linux voice-check job to ubuntu-24.04 (t-1490)
- *(render-worker)* give the two loop tests a 2 s budget (t-1516)

## [9.0.1] - 2026-11-03

### Fixed

- *(apple-model,ci)* build the Swift bridge with Xcode 26 release runners (t-1509)

## [9.0.0] - 2026-11-02

### Added

- *(ui)* About entry with the version and changelog (t-1236)
- *(session,ui)* [**breaking**] deck-only packs open in their own tab linked to their deck (t-1200, t-1224, t-1226, t-1227, t-1228, t-1229, t-1230, t-1232, t-1234, t-1235)
- *(agent,platform)* OKU_SLIDES_DEBUG_ACP logs ACP messages both ways (t-1256)
- *(ui,session)* [**breaking**] pack and theme tabs, the interface (t-1157)
- *(agent)* choose the ACP agent model per preset (t-1257, t-1258, t-1259, t-1260, t-1261, t-1262, t-1263, t-1264)
- *(mcp,session,agent)* [**breaking**] each tab kind gets its own agent tools, instructions and context; a deck's agent opens pack and theme tabs (t-1191)
- *(ui)* a toolbar button opens the deck's history (t-1292)
- *(ui)* the history bar's Back button becomes Close the history (t-1294)
- *(ui,session,mcp)* [**breaking**] the stage grid shows only while dragging (t-1283)
- *(core,session,ui,typst)* # to ###### headings in editing markdown (t-1284)
- *(mcp,agent,session,local-agent,ui)* [**breaking**] lot 7 follow-ups (t-1152, t-1277, t-1278, t-1279, t-1280, t-1281, t-1282)
- *(ui,session,i18n)* t-1152 small UI batch (t-1254, t-1266, t-1252, t-1250, t-1265, t-1311)
- *(core,session,agent,mcp,cli,platform,ui)* [**breaking**] token usage ledger in each deck (t-1296)
- *(session,mcp,agent,platform,i18n,ui)* [**breaking**] lot C, session and agent follow-ups of the t-988 review (t-1004, t-1007, t-1003, t-1072, t-1073, t-956, t-1005, t-1326)
- *(platform,app,ui,ci)* resumable model downloads, sturdier updates, isolated signing (t-1052, t-976, t-979, t-985, t-986, t-984, t-977, t-978, t-1210)
- *(session,core,mcp,render,import,typst,ui)* [**breaking**] lot G, theme picker and add carousel (t-1085, t-1076, t-1077, t-962, t-963, t-964, t-1086, t-1352)
- *(import,chart,session,reference,ui)* [**breaking**] lot E, PPTX import follow-ups (t-1362, t-954, t-955, t-937, t-957, t-961, t-960, t-1295)
- *(core,session,mcp,local-agent,agent,ui,i18n)* duplicate and reorder items in a pack tab's pile (t-1249)
- *(a2ui,mcp,session,local-agent,i18n,ui)* the A2UI playbook, every component in its variants (t-1312)
- *(ui,session,a2ui,core,i18n)* pack editor layout with a slim list and side-by-side form (t-1392)
- *(core,session,agent,mcp,ui,typst)* agent guides in packs and themes (t-1267)
- *(ui,session,i18n)* pack tabs stack a thumbnail strip, the preview, then Settings and Code tabs (t-1419)
- *(ui,session)* pack guides for agents as tabs of Commun, Commun tile with an icon (t-1492)
- *(a2ui,session,i18n,ui)* pack editor follow-ups: field help, base labels, labelled copies (t-1415, t-1416, t-1417)
- *(import,chart,session,render,ui,i18n)* lot J, hi-fi chart axes and bars, lot E follow-ups (t-1384, t-1385)
- *(agent,local-agent,apple-model,mcp,platform,session,ui,i18n)* local agent fallback, diagnose tool, Apple engine and eval set (t-1021, t-1023, t-1024, t-1025, t-1009)
- *(agent,session,core,render,cli,ui,i18n)* agent works in its tab's own folder, received packs and themes install only on validation (t-1413, t-1414)
- *(session,mcp,agent,ui,i18n)* [**breaking**] hub inspector, data pane, popovers and receipt traces (t-1502, t-1503, t-1504, t-1505, t-1506, t-1507, t-1508)

### Fixed

- *(render,session)* a deck color the theme lacks draws in ink-muted with a deck warning instead of failing the render (t-1293)
- *(render-worker)* images no longer draw as fallback frames after a worker restart (t-1295)
- *(ui)* history slider keeps its width whatever the caption or theme (t-1375)
- *(ui)* history bar gives the slider 65% of the free width (t-1375)
- *(ui)* history bar gives the slider 75% of the free width (t-1375)
- *(session,ui,cli,app,i18n)* [**breaking**] pack tab follow-ups, batch F (t-1329, t-1237, t-1207, t-1239, t-1238, t-1251, t-1255)
- *(i18n,core,render,stt,session,a2ui,ui)* batch B hardening (t-959, t-981, t-965, t-969, t-1142, t-1206, t-1075, t-1090, t-1343)
- *(session,agent,cli,ui,i18n)* usage ledger follow-ups, batch D (t-1313, t-1310, t-1309, t-1307, t-1308, t-1314)
- *(build)* run just web and just playbook on Vite port 5174 (t-1391)
- *(ui)* renumber the pile order e2e spec to 310 (t-1249)
- *(deps)* bump zip 9.0.4 to 9.1.3 for GHSA-m665-v7pm-7grj (t-1401)
- *(session,mcp)* mark agent-made pile copies, drop marks an undo removes (t-1386, t-1402)
- *(session)* key agent widget marks to the source the agent wrote (t-1403)
- *(i18n,session,core,render,platform,stt,chart,ui)* lot H hardening of arguments, widget caps, resume budget and model sizes (t-1379, t-1381, t-1382, t-1383, t-1376, t-1440)
- *(app,session,ui)* guarded quit, per-window command capabilities, web-watch, pack tab leftovers (t-1377, t-980, t-1387, t-1378)
- *(ui,i18n)* isolate string arguments of t() with FSI/PDI, Rust localizer stays raw (t-1380, t-1442)
- *(session,mcp,ui,i18n)* agent guide follow-ups: approval scope, shipped guides, receipt lines (t-1420, t-1421, t-1422, t-1423, t-1424)
- *(ui)* send a ColorField picker value once it settles (t-213)
- *(ci)* set release-plz git_only on oku-slides-app only (t-1184)

### Performance

- *(core,session,ui)* lot G follow-ups, shared assets, live digits, one add opener (t-1388, t-1389, t-1390)

### Documentation

- *(session,ui)* AGENTS.md rules for the agent-surfaces fixture and ContextMenu (t-1252, t-1250)
- *(agents)* re-check main right before squashing a worktree branch (t-1296)

### Other

- *(render-worker)* Windows job for the render worker, parent check by pid and start time (t-1471, t-341)
- *(deps,core)* bump loro to 1.17.1, drop the commit before each list mov (t-893, t-223)
- *(deps,import)* bump office2pdf to 0.10 for zip 9 (t-899, t-888)
- bump the actions group with 5 updates

## [8.0.0] - 2026-10-28

### Added

- *(stt)* [**breaking**] dictation API through async-openai with Azure support (t-1233)

## [7.0.0] - 2026-10-27

### Added

- *(platform)* OKU_SLIDES_DEBUG_NETWORK turns on HTTP and TLS debug logs (t-1217)
- *(session,ui)* [**breaking**] themes open in their own tab from Packs du deck (t-1156, t-1218, t-1219, t-1220, t-1221, t-1222, t-1223)

### Fixed

- *(stt)* keep an unreadable dictation config.json aside (t-1216)

### Documentation

- *(aide)* document every environment variable in the help (t-1225)
- *(aide)* add OKU_SLIDES_DEBUG_NETWORK to the network help slide (t-1217, t-1225)

## [6.0.0] - 2026-10-26

### Added

- *(session,mcp,ui)* [**breaking**] library packs open in their own tab beside a preview deck (t-1155, t-1192, t-1193, t-1194, t-1195, t-1196, t-1197)

### Fixed

- *(updater)* log the bundle URL and endpoint of a failed download (t-1212)

### Documentation

- *(readme)* document the config.toml file (t-1215)

## [5.2.0] - 2026-10-25

### Added

- *(stt)* query parameters and custom headers for the dictation API (t-1213)

## [5.1.1] - 2026-10-25

### Fixed

- *(ci)* pass secrets to the update mirror called by Release (t-1209)
- *(ci)* refresh Cargo.lock in release-prepare.sh (t-1209)
- *(stt)* trust the system certificate store for outgoing TLS (t-1211)

## [5.1.0] - 2026-10-25

### Added

- *(updater)* serve updates from updates.okutheory.com, mirror first (t-1209)

### Documentation

- *(adr)* name the update mirror bucket oku-updates (t-1209)

## [5.0.0] - 2026-10-25

### Fixed

- *(platform)* [**breaking**] lint hardening follow-ups, pinned toolchain and four panic or validation fixes (t-1201, t-1202, t-1203, t-1204, t-1205)

### Other

- *(lints)* enable clippy pedantic, missing_docs and rust_2018_idioms workspace-wide (t-1186)

## [4.0.0] - 2026-10-25

### Added

- *(ui)* « Rechercher des mises à jour… » dans le menu principal (t-1170)
- *(agent)* coller une image dans le chat de l'agent — validée au collage, montrée à l'agent en bloc image, ajoutée au deck quand une op la cite (t-1161, t-1162, t-1163, t-1164, t-1165, t-1166, t-1167, t-1168, t-1169)
- *(packs)* brouillons de la bibliothèque figés à l'adoption par un deck, spec et plan des onglets pack et thème (t-1152, t-1153, t-1158, t-1159, t-1160)
- *(ui)* copier un élément dans une fenêtre et le coller dans une autre (t-1182)
- *(ui)* [**breaking**] réglages de la dictée et de l'agent en boîte A2UI du dock, pilotés par MCP, API réservée à l'utilisateur (t-1144, t-1146, t-1147, t-1148, t-1149, t-1150, t-1151)
- *(agent)* [**breaking**] une conversation de l'agent par onglet, AgentScope supprimé (t-1152, t-1154, t-1173, t-1174, t-1175, t-1176, t-1177)

### Fixed

- *(session)* l'asset inconnu dit à l'utilisateur, l'agent garde son message (t-1171)
- *(session)* coller dans un autre onglet un élément copié apporte les octets de ses images (t-1178)

### Documentation

- *(agents)* le premier build d'un worktree part à froid (t-1181)

### Other

- *(deps)* happy-dom 21.0.4, avis zod ignoré en attendant zod 4 (t-1172)
- *(deps)* @a2ui/react et @a2ui/web_core 0.14.0 (t-1180)
- *(harness)* [**breaking**] adopt Conventional Commits in English and enforce them (t-1183)
- *(release)* [**breaking**] release-plz release PRs and tags, scheduled scan with machete, metrics and UI security gates (t-1184, t-1185, t-1198)
- *(audit)* drop the CodeQL job, the repo's default setup already runs CodeQL (t-1198)
