# Word parity checklist

The single checklist: the independent audit of main at cd235a1 (below), with what changed since it here.

## Since the audit

Each item counts as done only once its test is green in CI. The program is not run by hand on the build machine.

| Row | Change | Proof |
|---|---|---|
| PG-1 | Typing test through the session's layout cache added; layout unchanged so far | `typing_across_pages_leaves_no_gap_at_the_top` |
| SP-1 | Windows builds measure single line spacing with the OS/2 win values, as Word for Windows does | `windows_lines_use_the_win_box_and_the_leading_it_leaves`; not yet compared with Word PDFs |
| HF-1 | Insert, Navigation and Position groups on the Header & Footer tab; Esc already closes | no test of the new groups; section tag and other views still open |
| ED-1 | Dragging the selection moves it, with Ctrl copies it, one undo step | `a_dragged_selection_moves_or_copies`; no pointer test, no drop caret |
| FF-1, FF-2 | Not started | |
| Popups | One dropdown or menu at a time; a click outside and Esc close it | `only_one_ribbon_dropdown_is_open`, `every_ribbon_dropdown_closes_the_one_before`, `only_one_context_menu_is_open`, `popup_screens` |
| Single instance | A file opened again is shown in the running window | build step "One instance, however often a file is opened" |
| Paragraph dialog | Outline level and Set As Default | `the_paragraph_dialog_reads_the_outline_level`; Set As Default changes this document's Normal style only, not tested |

---

# WriteWaraq (كتابة ورق) compared with Microsoft Word for Windows: UX, UI and features audit

**Date:** 18 Dec 2026. **Reviewer:** an independent read-only review. Nothing was run, built, edited or pushed.

## What was audited

**Code**
- The code audited is `waraq-apps/writewaraq` main at commit **cd235a1** (0.20.9, 18 Dec 15:53). It was cloned read-only into a scratch folder.
- The local clone `C:\w\writewaraq` is **stale**: branch `waraq-rebrand-wip` at 53f698a (8 Dec), 10 days and the whole 0.20.6–0.20.9 series behind. It was not used.
- 0.20.9 already contains first fixes for most of the owner's complaints (commits 34b0dae, af9b861, 172cd10). **Its CI build had not passed when this was written**: the last runs were cancelled and one was still in progress. The fixes therefore have **no build evidence yet**.

**Screenshots**
- The 56 CI screenshots are of **0.20.8**, so they predate the 0.20.9 fixes.
- The owner's pictures are 73–80.png.

**Dialog layouts**
- Many dialogs are drawn by the external crate `waraq` (WaraqLibs v1.0.3), which is not in this repo: Paragraph, Page Setup, Find/Replace, Tabs, Columns, Hyperlink, the Save prompt and every form footer.
- Their layout can only be judged from screenshots (79.png for Paragraph). Fixes for them go in **waraq-libs**, not in writewaraq.

**Evidence paths**
- Paths are repo-relative.
- Two short forms are used: `ui/…` means `crates/ui-egui/src/…`, and `eng/…` means `crates/engine/src/…`.

**Status words**
- **Missing**: not there.
- **Broken**: there, but wrong.
- **Different**: there, but not as in Word.
- **Unverified**: cannot be confirmed without running the program or reading WaraqLibs.
- **Fixed-0.20.9**: a fix was pushed today but has not been tested yet.
- **OK**: matches Word.

**Rules followed**
- No Microsoft icons or assets: every icon fix means our own drawing from the approved Waraq icon set.
- Arabic must mirror.
- No feature that depends on another company's online service is proposed. Such features are flagged for removal instead.

---

## Top 20 (P0 and P1), ranked by what a Word user notices in the first 10 minutes

| # | ID | Item | Status | Pri | One-line fix |
|---|---|---|---|---|---|
| 1 | PG-1 | Enter at the bottom of page 1 leaves a gap at the top of page 2 | Unverified (likely still open) | P0 | 0.20.9 added a test only and changed no layout code. Reproduce with the owner's file through the editing path, then fix |
| 2 | SP-1 | Spacing can't be made small enough | Fixed-0.20.9 (part) | P0 | Auto spacing no longer beats a typed value. Still to do: measure line height against Word for Windows (Arabic fonts) and add dialog spin boxes |
| 3 | HF-1 | Header and footer "don't work" | Fixed-0.20.9 (part) | P0 | Contextual tab added. Still to do: the full tab, Esc to close, the "Header/Footer" tag and the dashed line, then an owner retest |
| 4 | ED-1 | No drag-and-drop of selected text (move, or copy with Ctrl) | Missing | P0 | Drag inside the selection moves it as one undo step |
| 5 | FF-1 | .docx never tested on real-world files; unknown XML inside stories is dropped on save | Missing | P0 | Commit a corpus of 50+ files and a round-trip page-image gate; keep unknown elements |
| 6 | PD-1 | Paragraph dialog: side button column, tall, no spin boxes | Different | P1 | Word layout in WaraqLibs: two-column spacing, spinners, bottom button row with Tabs… and Set As Default |
| 7 | CM-1 | Right-click menu: paste icons are placeholders, search opens another box, list rows missing | Fixed-0.20.9 (part) | P1 | Own Paste Options icons, inline search, Continue Numbering, Set Numbering Value |
| 8 | CM-2 | Right-click on a link, tracked change, picture or header gives the plain text menu | Missing | P1 | A menu per target |
| 9 | RB-1 | Ribbon icons bigger than Word's and ignore the disabled/ink tint (B, I, U look disabled; disabled Cut stays coloured) | Broken | P1 | 32/16 px; shared icons take the tint |
| 10 | ED-2 | No floating Paste Options button after a paste | Missing | P1 | Chip at the end of the paste; Ctrl opens it |
| 11 | KB-1 | Ctrl+Right Shift / Ctrl+Left Shift (paragraph direction) don't work | Missing | P1 | Read the left/right Shift from Windows |
| 12 | KB-2 | Ctrl+G runs Find Next instead of opening Go To | Different | P1 | Ctrl+G → Go To on Windows |
| 13 | MT-1 | Mini toolbar: no Format Painter; Styles opens a pane, not a gallery | Different | P1 | Add both as in Word |
| 14 | OB-1 | Bring Forward / Send Backward change wrapping instead of order | Broken | P1 | Change the stacking order (`z`); add To Front and To Back |
| 15 | FD-1 | Font dialog: no Advanced tab, no style or size lists, no underline style, no Set As Default | Different | P1 | Word's two-tab layout |
| 16 | CH-1 | App mark is a blue tile with a white "W" (Word look-alike); the Help tab uses the Discord logo | Broken | P1 | WriteWaraq mark and Waraq family mark from the Waraq icon set |
| 17 | CH-2 | Greyed buttons for other companies' online services (Dictate, Translate, Researcher, Ink to Math, Block Authors) | Different | P1 | Remove them rather than show them disabled |
| 18 | SB-1 | Status bar: no proofing (spelling) icon and no right-click "Customize Status Bar" | Missing | P1 | Add both |
| 19 | BS-1 | Save As has no file-name box or type list (only Browse…) | Different | P1 | Inline name, type and Save |
| 20 | RV-1 | Track changes: no Simple Markup or Original view | Missing | P1 | Add both modes |

Next in line (P1): Print page (Margins, Page Setup link, Sides), Page Setup "Apply to", Find direction and Format…, the Go To list, Insert Table AutoFit, access keys in dialogs, the Layout Options button on pictures, drag to reorder in the navigation pane, and the ribbon collapse/display-options button.

---

## 1. The owner's seven complaints, checked in the code

| ID | Complaint | Word behaviour | Status at cd235a1 | Root cause / evidence | Impact | Fix + acceptance test | Pri |
|---|---|---|---|---|---|---|---|
| CM-1 | Right-click menu has no icons, search box, Paste Options or mini toolbar | Search box at the top, icons on every row, a Paste Options icon row, list rows; mini toolbar shown with it | Fixed-0.20.9 (part) | The 0.20.8 menu (73.png) had text rows only. 0.20.9 adds a "Search the menus" row, a Paste Options heading and icon row, and Font/Paragraph/Link/Comment icons (`ui/canvas/context_menu.rs:144-171, 175-238`). **Left open:** (a) the search row only opens the title-bar search (`:177-179`); Word filters inline. (b) Merge Formatting uses the format-painter icon and Keep Text Only uses the Font-dialog icon (`:158-161`); the checklist itself calls them placeholders (`docs/word-parity.md`). (c) No Keep Source / Picture option. (d) No Continue Numbering / Set Numbering Value (`:213-219`). (e) Translate is shown permanently disabled (`:233`, `eng/catalog.rs:553` = online service) | First thing a Word user sees on right-click | (a) An inline filter box as the first row. (b) Four own Paste Options icons from the Waraq set (Keep Source, Merge, Picture, Text Only). (c) Remove Translate. (d) Add the two list rows. Test: right-click in a list item 1 of a second list → "Continue Numbering" → shows 3.; typing "font" in the menu leaves only Font… | P1 |
| MT-0 | No mini toolbar | Mini toolbar with the right-click menu and on selection | OK (exists) / Different | It exists (`ui/mini_toolbar.rs:1-3`, shown in 73.png). 0.20.9 adds Bullets, Numbering, Styles and New Comment beside the menu (`ui/mini_toolbar.rs:281-293`). See MT-1 for the rest | – | see MT-1 | – |
| RB-1 | Ribbon icon size and line weight differ from Word | 32×32 large and 16×16 small at 100%, hairline strokes, disabled icons grey, monochrome glyphs in full-contrast ink | Broken | `ui/ribbon.rs:85` `RibbonLook::new(36, 17)` (36 large, 17 small). Shared Waraq icons are painted as pre-rendered textures with a WHITE tint and ignore the colour argument (`ui/icons/shared.rs:122-129`). So disabled icons are never greyed (Cut/Copy stay coloured with grey labels in ribbon-en-light-100.png), and B/I/U look paler than Word's | The first screen looks "not Word" | Large 32, small 16. Shared icons multiply by the state tint (disabled → grey, normal → ink). Redraw any glyph heavier than Word's hairline in the Waraq set at 1 px/16 px. Test: at 100% the rendered icon boxes are 32/16 px; a disabled Cut has saturation ≈0; light-theme B contrast ≥ 4.5:1 | P1 |
| PD-1 | Paragraph dialog: side button column, tall layout, no spin boxes | Fixed ~470 × 520 px. Two tabs. Spacing Before/After in a left column, Line spacing/At beside them. Spin arrows (Before/After step 6 pt; At step 0.5 for Multiple). OK/Cancel bottom-right, **Tabs… and Set As Default bottom-left**. Outline level under General. Grey-text preview | Different | Drawn by WaraqLibs `ParagraphDialog` (`ui/dialogs/paragraph.rs:37-39`). 79.png shows OK/Cancel/Tabs… in a column on the right, every field stacked one per row (≈1000 px tall), and no spin arrows. Set As Default is not handled (`paragraph.rs:46-58` handles only `open_tabs`). No Outline level field | The most-used dialog feels foreign; it doesn't fit a 768-px laptop | In WaraqLibs, a `word(true)` layout: bottom footer row (Tabs…, Set As Default… on the left; OK, Cancel on the right; mirrored in Arabic), spinners on every numeric field, Spacing in two columns, height ≤ 560 px at 100%. In writewaraq, Set As Default changes the Normal style. Test: a screenshot gate in en and ar; the Before spinner goes 0→6→12; Enter = OK | P1 |
| SP-1 | Line and paragraph spacing can't be made small enough; the control doesn't step | Typed 0 pt always gives 0. Before/After spinners step 6 pt. "Multiple" accepts 0.06–132. Single spacing = the font's Windows line height | Fixed-0.20.9 (part) | **Main cause (fixed today):** automatic "HTML" spacing (14 pt) stayed on under a typed value. `eng/cmd/para/format.rs:133-140` now turns it off, and `para.spacing` does the same (`eng/cmd/para.rs:103-125`). Layout tab spinners step 6 pt (`ui/ribbon/layout.rs:203, 211`). Test `ui/ribbon/tabs.rs` "zero space beats automatic". **Still open:** (a) The dialog has no spin boxes (PD-1). (b) Single line height uses the **hhea** metrics, the rule of Word for **Mac** (`crates/fonts/src/word.rs:865-888`, comment "Word on macOS"). Word for Windows uses the OS/2 win ascent/descent (GDI). For Arabic fonts whose hhea and win values differ, line height won't match Word for Windows. (c) Not tested on an imported .docx whose *style* has auto spacing | Text looks double-spaced next to Word (80.png) | (a) see PD-1. (b) On Windows, take win metrics (with external leading as GDI computes it) and keep hhea for macOS; check with Word PDFs of Arial, Times, Calibri, Sakkal Majalla, Traditional Arabic and Noto Naskh at 11/14/20 pt. (c) A test: a docx with style-level `beforeAutospacing`, set 0 in the dialog → 0 gap. Acceptance: line pitch within 0.25 pt of Word's PDF for each font | P0 |
| RU-1 | Ruler drag shows no full-page guide | A dashed vertical line over the whole page while an indent or margin marker is held (Alt shows the measurements) | Fixed-0.20.9 | `ui/canvas/rulers.rs:168-196` draws a dashed line and a distance label. Caveats: the side-ruler case is found by a 24 px strip at the left of the canvas (`:177`) and would break if the side ruler moves (for example in RTL, or with the nav pane open). There is no automated test (the checklist says so). The label is always shown (Word shows it only with Alt) | Positioning indents by eye | Hit-test the real vertical-ruler rect. In RTL, check the strip is on the right. Show measurements with Alt (Word) or keep them always (acceptable). Test: a UI harness drags the first-line indent and checks the dashed shape spans page top to bottom; same in Arabic | P1 |
| PG-1 | Enter at the bottom of page 1 leaves a blank gap at the top of page 2 | Text that flows to a new page starts exactly at the top margin; space before is dropped at a natural page top | **Unverified (likely still open)** | 0.20.9 (af9b861) added only the test `crates/layout/src/tests.rs:22001-22026`; **no layout code changed**. So the case the test covers (fresh full layout, Exactly 14 pt, widow control off, one-line paragraphs) already passed before. It doesn't cover the owner's case: default Normal (Multiple, widow control on), multi-line Arabic paragraphs, keep-with-next headings, the **incremental editing path** (the per-paragraph cache, `crates/layout/src/cache.rs:8-35`, whose key includes `space_before`), or the branch where a paragraph starting with a page-break mark keeps its space before on the new page (`crates/layout/src/flow.rs:912-917`). Suspects in order: the cached ParaLayout reused with a stale `space_before` after Enter; the widow/orphan move leaving the gap on page 1 (seen as a gap on page 2); the page-break-mark branch | Visible on the first long document; makes the program look broken | Get the owner's document. Reproduce headless (`writewaraq-cli` layout dump) after scripted `text.enter` at the end of page 1's last line. Add an editing-path test: build the doc, lay out, run Enter through `Session::run`, lay out again with the same cache, and assert page 2's first line y = top margin (±0.5 pt) for Normal 1.08/8 pt after, widow on, Arabic text. Acceptance: the owner's file shows no gap in 0.20.10 | P0 |
| HF-1 | Header and footer don't work | Double-click the top or bottom margin opens the header/footer: body dimmed, a dashed line with a "Header"/"First Page Header -Section 1-" tag, and the Header & Footer tab (Header/Footer/Page Number; Date & Time, Document Info, Quick Parts, Pictures; Go to Header/Footer, Previous, Next, Link to Previous; Different First/Odd & Even/Show Document Text; Header/Footer from top/bottom, Insert Alignment Tab; Close). Double-clicking the body or Esc closes it | Fixed-0.20.9 (part) | The engine and canvas paths exist: double-click enter/leave (`ui/canvas/input.rs:392-416, 553-579`), create-if-missing (`eng/cmd/insert/header_footer.rs:122-166`), and first/odd-even/link support. 0.20.9 adds the contextual tab (`ui/ribbon/tabs.rs:144-146`, `ui/ribbon/header_footer.rs:26-42`) with a test. **Still open:** the tab has no Insert, Navigation (Go to Footer, Previous, Next) or Position groups, and no Show Document Text. Esc-to-close was not found in the canvas keys. The section tag on the band was not checked. The enter path only works in Print view with read mode off (`input.rs:118-122`); Web/Draft views give no feedback | Users can't find how to edit or leave the header | Complete the tab (Navigation, Position, Insert), Esc closes, show the tag "Header -Section n-" (Arabic: «رأس الصفحة -المقطع n-»). In Draft/Web views, switch to Print Layout on Insert › Header (Word does). Test: in a 2-section doc, double-click the top margin of page 1 → type → Go to Footer → Next → Esc; the body caret is back where it was and `w:headerReference` is saved | P0 |

---

## 2. Pagination, spacing and layout

| ID | Item | Word behaviour | Status | Evidence | Impact | Fix + acceptance test | Pri |
|---|---|---|---|---|---|---|---|
| PG-2 | Widow/orphan, keep with next, keep lines, page break before | As in Word for Windows | OK | `crates/layout/src/flow.rs:550-600` (keep_together, Word 2013 rules) | – | – | – |
| PG-3 | Space before dropped at a natural page top, kept after a section break | Word for Windows, compat 15 | OK | `flow.rs:473-490` | – | – | – |
| PG-4 | Default view: one page centred at 100% | One page (Multiple Pages is a View choice) | Unverified | `ui/canvas.rs:869` `min_columns: 1` lets the page framework tile; ribbon-en-light-100.png shows two pages side by side at 100% on 1920 px | First screen looks unlike Word | Check against Word on the same monitor. If Word shows one, tile only when `multi_page` is on or zoom < 70%. Test: 1920×1080, 100% → one page | P2 |
| PG-5 | Line height (single) | Windows GDI metrics | Different | see SP-1(b) | – | see SP-1 | P0 |
| PG-6 | Sections and section breaks, columns | Present | OK | `docs/word-parity.md` | – | – | – |

## 3. Editing and selection

| ID | Item | Word behaviour | Status | Evidence | Impact | Fix + acceptance test | Pri |
|---|---|---|---|---|---|---|---|
| ED-1 | Drag-and-drop text | Drag a selection to move it; Ctrl+drag copies; a dotted insertion caret | Missing | A press inside the selection just moves the caret (`ui/canvas/input.rs:490-492`); `docs/gaps.md:440` | A daily gesture fails | Start a drag when the press is inside the selection; on release run move/copy as one undo step; works across pages and into table cells. Test: select "abc", drag to the end → moved; Ctrl+Z restores it; Ctrl+drag leaves the original | P0 |
| ED-2 | Paste Options button after a paste | A floating (Ctrl) chip: Keep Source / Merge / Picture / Keep Text Only | Missing | `docs/gaps.md:149` | Can't undo a paste's formatting | Chip at the paste end; Ctrl opens it; K/M/U/T choose; re-paste as one undo step. Test: paste rich text, Ctrl, T → plain text | P1 |
| ED-3 | Insert key overtype | Insert toggles overtype when the option is on | Broken | Option exists (`eng/prefs.rs:33`, `ui/options.rs:566`), no key bound (`ui/keys/canvas.rs:1` PLAN note) | The setting does nothing | Bind Insert → `text.overtype` while the option is on. Test: option on, Insert, type → characters replaced | P2 |
| ED-4 | Ctrl+Y | Redo, or Repeat when there is nothing to redo | Different | `eng/cmd/edit.rs:76`; F4 = repeat (`eng/cmd/tools/specs.rs:21-25`) | Repeat habit fails | Ctrl+Y falls back to `edit.repeat`. Test: Bold, move, Ctrl+Y → bold again | P2 |
| ED-5 | F8 Extend mode | First press turns on extend; later presses grow word → sentence → paragraph → doc; Esc ends | Different | `eng/cmd/tools/specs.rs:361-375` (no sticky mode) | Keyboard users | Sticky extend flag + "EXT" status. Test: F8, Right×3 → 3 characters selected | P2 |
| ED-6 | Click / double / triple click, margin clicks, Shift+click, Alt+drag | As Word | OK | `ui/canvas/input.rs:436-515` | – | – | – |
| ED-7 | Undo grouping and the undo list dropdown | Typing run = 1 step; format = 1 step; dropdown | OK | `eng/session/run.rs:220-237`; `eng/cmd/edit.rs:61-68` | – | – | – |
| ED-8 | Format painter single / double click | As Word | OK | `ui/ribbon/home.rs:166-190` | – | – | – |
| ED-9 | AutoCorrect: capitals, (c), smart quotes, dashes, fractions, ordinals, URL links, auto-lists, --- borders, Ctrl+Z undoes the correction | As Word | OK | `docs/typing-parity.md:87-316`; `eng/cmd/text/autoformat.rs:26-38` | – | Add an Arabic smart-quote test (`"نص"` → “نص”) | P2 |

## 4. Keyboard shortcuts

| ID | Item | Word behaviour | Status | Evidence | Impact | Fix + acceptance test | Pri |
|---|---|---|---|---|---|---|---|
| KB-1 | Ctrl+Right Shift / Ctrl+Left Shift | Paragraph RTL / LTR | Missing | `para.rtl`/`para.ltr` have no key (`eng/cmd/para.rs:59-62`); egui `Modifiers` can't tell the left and right Shift apart | Arabic users switch direction all day | Read the Windows left/right Shift (raw key events or winit physical key); fire on Shift release with Ctrl held and no other key. Test: an Arabic paragraph, Ctrl+Left Shift → LTR and left aligned | P1 |
| KB-2 | Ctrl+G | Go To | Different | `eng/cmd/edit.rs:138` (Find Next); Go To is F5/Ctrl+Alt+G (`:169`) | Wrong dialog | Windows map: Ctrl+G → `edit.goto`; F3/Shift+F3 keep Find Next/Previous… but Shift+F3 is Change Case in Word, so Find Next stays on Ctrl+PgDn. Test: Ctrl+G shows the Go To tab | P1 |
| KB-3 | Coverage | ≈250 defaults | Different | 158 on Windows (`docs/gaps.md:119`) | Missed habits | Walk Word's published list; add the rest. Test: a table-driven key test | P2 |
| KB-4 | Ctrl+E/L/R/J, Ctrl+1/2/5/0, Ctrl+M/T (+Shift), Ctrl+]/[, Ctrl+Shift+>/<, Ctrl+Space/Q, Ctrl+Shift+N, Ctrl+Alt+1/2/3, Ctrl+D, Shift+F3, Ctrl+K, Ctrl+Alt+M, Ctrl+Shift+E, F7, F12, Ctrl+P, Ctrl+W, Alt+=, Ctrl+Shift+8, Shift+F10, Ctrl+Shift+C/V, Alt+Shift+↑/↓, Shift/Ctrl/Ctrl+Shift+Enter, Ctrl+H, Ctrl+F1 | As Word | OK | `eng/cmd/para.rs:38-168`, `eng/cmd/format.rs:141-197`, `eng/cmd/edit.rs:17-189`, `ui/app/commands.rs:731-732` | – | – | – |
| KB-5 | Ctrl+F opens the Navigation pane search | As Word | Unverified | `eng/cmd/edit.rs:128`; `ui/panes/nav.rs:75` | – | Check in the build | P2 |

## 5. Context menus and mini toolbar

| ID | Target | Word items | Status | Evidence | Impact | Fix + acceptance test | Pri |
|---|---|---|---|---|---|---|---|
| CM-1 | Text | see §1 | Fixed-0.20.9 (part) | `ui/canvas/context_menu.rs:175-238` | – | see §1 | P1 |
| CM-2 | Hyperlink | Edit Hyperlink, Open Hyperlink, Copy Hyperlink, Remove Hyperlink | Missing | Only "Link…" (`context_menu.rs:237`); `insert.removeLink` exists (`eng/cmd/insert.rs:62`); link hit test `ui/canvas/links.rs:19` | Can't unlink from the menu | Four rows when the click is on a link. Test: right-click a link → Remove Hyperlink → plain text | P1 |
| CM-3 | Tracked change | Accept / Reject Change at the top | Missing | Only on the ribbon (`ui/ribbon/review.rs:126-149`) | Slow review | Rows when the caret is in a revision. Test: accept from the menu clears that revision only | P1 |
| CM-4 | Picture / shape | Change Picture ►, Group, Bring to Front ►, Send to Back ►, Link, Insert Caption, Wrap Text ►, Edit Alt Text, Size and Position…, Format Picture…, Save as Picture… | Different | `context_menu.rs:250-281` (Change, Reset, "Size and Crop…" only switches tab, Crop, Caption, Wrap, View Alt Text) | Missing z-order and dialogs | Add the rows (z-order after OB-1). Test: two overlapping pictures → Send to Back → the other is drawn on top | P1 |
| CM-5 | Table cell | Insert ►, Delete Cells… (dialog: shift left / up / row / column), Split, Merge, Border Styles ►, Text Direction…, Table Properties… | Different | `context_menu.rs:282-322`; delete always shifts left (`eng/cmd/table.rs:51-67`); no Border Styles (`docs/gaps.md:148`) | Table edits slower | Delete Cells dialog; Border Styles submenu. Test: Delete Cells › Shift cells up | P1 |
| CM-6 | List paragraph | Adjust List Indents…, Continue Numbering, Set Numbering Value…, Restart at 1 | Different | 0.20.9 adds Adjust (opens the Paragraph dialog, not Word's small dialog) and Restart (`context_menu.rs:213-219`); `para.setNumberingValue` has no UI (`eng/cmd/tools/specs.rs:300`); no continue command | Lists hard to fix | Add Continue Numbering and Set Numbering Value…; a small Adjust List Indents dialog (number position, text indent, follow with: Tab/Space/Nothing). Test as CM-1 | P1 |
| CM-7 | Header/footer zone | Edit Header / Edit Footer | Missing | Ribbon only (`ui/ribbon/insert.rs:373, 388`) | Discoverability (adds to HF-1) | Row when right-clicking the band. Test: the row enters the header | P2 |
| CM-8 | Misspelled word | Suggestions on top, Ignore All, Add to Dictionary | OK | `context_menu.rs:181-202` | – | – | – |
| CM-9 | Field, comment | Update / Edit / Toggle Field Codes; Reply / Resolve / Delete | OK | `context_menu.rs:239-249`; `ui/canvas/balloons.rs:33, 143-151` | – | – | – |
| CM-10 | Menu chrome | Underlined access keys always visible in a mouse-opened menu? (Word shows them) | Different | `docs/word-parity.md` "underlined access keys show on Alt only" | Minor | Show access keys whenever the menu has keyboard focus. Test: Shift+F10 then P opens Paragraph | P2 |
| MT-1 | Mini toolbar contents | Font, size, A↑ A↓, **Format Painter**, Styles gallery ▾; B I U, highlight, font colour, bullets ▾, numbering ▾, Styles, New Comment | Different | `ui/mini_toolbar.rs:191-293`: no Format Painter; Styles opens the Styles pane (`view.stylesPane`), not a gallery; bullets and numbering without ▾ libraries; it has align buttons Word doesn't | Most-used formatting bar | Add Format Painter, a Styles gallery drop-down, and ▾ on bullets/numbering; keep alignment only if the owner wants it. Test: the right-click bar shows 2 rows in Word order, mirrored in Arabic | P1 |
| MT-2 | Mini toolbar position | Right-click: bar **below** the menu when it fits (74.png); selection: fades in near the pointer and fades with distance | Different | 73.png (bar above the menu); `ui/mini_toolbar.rs:1-3` | Small | Place it below, or above when there's no room. Test: screenshot gate | P2 |

## 6. Ribbon tabs

(No Word icons are reproduced. Every new icon must be drawn in the Waraq set.)

| ID | Tab | Item | Word behaviour | Status | Evidence | Impact | Fix + acceptance test | Pri |
|---|---|---|---|---|---|---|---|---|
| RB-2 | All | Default tab set | File, Home, Insert, Draw (pen PCs), Design, Layout, References, Mailings, Review, View, Help | Fixed-0.20.9 | `ui/app/prefs.rs:93-102` hides Draw, Developer and Citations once; called at `apps/writewaraq/src/main.rs:843` | – | Test: a fresh profile shows Word's set | – |
| RB-3 | Home | "Format Painter" label | Full label | Different | `ui/ribbon/home.rs:173` "Format"; ribbon-en-light-100.png | Looks truncated | Full label. Test: visible at 100% and 150% | P1 |
| RB-4 | Home | Extra groups "Paragraph Tools", "Voice/Dictate", "Editor" | Word: Clipboard, Font, Paragraph, Styles, Editing (+ add-ins) | Different | `home.rs:564-637` | Busy, unfamiliar | Remove Voice (online). Fold Paragraph Tools into menus. Drop Editor or rename it Spelling. Test: Home has Word's five groups | P1 |
| RB-5 | Home | Styles gallery shrink order | The gallery keeps ≥3 tiles; Editing collapses first | Different | ribbon-en-light-150.png (Styles collapsed to a button) | Styles vanish at 150% | Collapse order: extras → Editing → gallery last. Test: at 1280 logical px ≥3 tiles show | P1 |
| RB-6 | Home | Paste menu | Paste Options icons + Paste Special… + Set Default Paste… | Different | `home.rs:304-313` | – | Same icon row as CM-1 + Set Default Paste… | P2 |
| RB-7 | Home | East Asian buttons always shown | Only with an East Asian editing language | Different | `home.rs:391-404` | Clutter | Hide by language. Test: en/ar profile hides them | P2 |
| RB-8 | Home | LTR/RTL buttons placement | Row 1 after the indents | Different | ribbon-en-light-150.png | – | Move. Test: order as 75.png | P2 |
| RB-9 | Home | Select ▾ menu | Select All, Select Objects, Select All Text With Similar Formatting, Selection Pane | Different | `home.rs:617-621` | – | Add the items | P2 |
| RB-10 | Insert | Links group | Three large buttons | Different | `ui/ribbon/insert.rs:146-160` (small stacked) | – | Large stacked. Test: matches 76.png's sizes | P2 |
| RB-11 | Insert | Cover Page gallery | Many designs + Remove Current Cover Page | Different | `insert.rs:44-52` (one design) | – | ≥6 own designs + Remove | P2 |
| RB-12 | Insert | Screenshot / Screen Clipping | Local capture | Missing | `eng/catalog.rs:551` | – | Local capture only | P2 |
| RB-13 | Design | Group layout | Document Formatting (with Themes) + Page Background | Different | `ui/ribbon/design.rs:14, 27, 87` | – | Two groups as 77.png | P2 |
| RB-14 | Layout | Page Setup order; Text Direction first; "Fit One Page" extra | As 78.png | Different | `ui/ribbon/layout.rs:84-158` | – | Word order; Text Direction only with RTL/East Asian languages | P2 |
| RB-15 | Layout | Arrange: Align/Group/Rotate labels; split Bring Forward/Send Backward | Labelled; split buttons | Different | `layout.rs:223-238` | Unlabelled icons | Labels + split buttons (after OB-1) | P2 |
| RB-16 | References | Researcher (online service) | – | Different | `ui/ribbon/references.rs:76-82` | Dead button | Remove | P1 |
| RB-17 | Review | Translate, Block Authors (online services) | – | Different | `ui/ribbon/review.rs:43-48, 173-178` | Dead buttons | Remove | P1 |
| RB-18 | Draw | Ink to Math (online service) | – | Different | `ui/ribbon/draw.rs:113` | – | Remove | P2 |
| RB-19 | View | Extras (Markdown, Zoom In/Out, Dark Mode, Full Screen, Templates); no Reset Window Position | Word set | Different | `ui/ribbon/view.rs:39, 95, 119-198` | Busier | Trim to Word's set + Markdown | P2 |
| RB-20 | Help | Help opens About; Licence reuses the help icon; "Waraq Apps" uses the Discord logo | Help pane, Feedback, What's New | Broken | `review.rs:227-247`; `crates/ui-egui/icons/discord.svg` | Brand misuse | Local Help pane; Waraq family mark; Send Feedback to our own site | P1 |
| RB-21 | Developer | Thin tab | Code, Add-ins, Controls, Mapping, Protect, Templates | Different | `review.rs:198-224` | – | Add Templates and Restrict Editing (tab stays hidden by default) | P2 |
| RB-22 | All | Ribbon height | ≈92–95 px at 100% | OK | ribbon-en-light-100.png | – | – | – |
| RB-23 | All | RTL mirroring of the ribbon | Mirrored | OK | ribbon-ar-light-100.png | – | – | – |
| RB-24 | All | Dialog launcher glyph | Small corner arrow | Different | `ui/ribbon.rs:203`; "⊟" in the screenshots | Not recognised | Own corner-arrow glyph in the Waraq set | P2 |
| RB-25 | All | Collapse chevron / Ribbon Display Options | ^ at bottom-right: Full-screen / Show tabs only / Always show | Missing | No chevron in ribbon-en-light-100.png; only `ui.collapseRibbon` (`ui/app/command_board.rs:244`) | Users can't find it | Add the button with 3 modes. Test: "Show tabs only" hides the body, a tab click shows it over the page | P1 |
| RB-26 | Dark | Style gallery tiles | Tiles on dark surface | Different | dark screenshots | Glare | Render tiles on the ribbon surface | P2 |

### Contextual tabs

| ID | Tab | Word behaviour | Status | Evidence | Impact | Fix + acceptance test | Pri |
|---|---|---|---|---|---|---|---|
| CT-1 | Header & Footer | see HF-1 | Fixed-0.20.9 (part) | `ui/ribbon/header_footer.rs:26-42` | – | see HF-1 | P0 |
| CT-2 | Picture Format | Adjust (Corrections, Color, Transparency, Compress, Change, Reset), Accessibility (Alt Text), Styles + Effects + Layout, Arrange, Size | Different | `ui/ribbon/picture.rs:29-187` (no Compress, Effects or Alt Text button) | – | Add Compress, Effects, Alt Text group | P2 |
| CT-3 | Table Design / Layout, Shape Format, Equation, Chart, SmartArt, Outlining | As Word | OK | `ui/ribbon/table.rs:43-336`, `ui/ribbon/tabs.rs:126-156`, `ui/equation_tab.rs:309-322` | – | – | – |

## 7. Window chrome, QAT, status bar, rulers, navigation pane

| ID | Item | Word behaviour | Status | Evidence | Impact | Fix + acceptance test | Pri |
|---|---|---|---|---|---|---|---|
| CH-1 | App mark | Each product's own mark | Broken | `ui/chrome/title_bar.rs:104-108` blue tile + "W"; ribbon-en-light-100.png | Word look-alike (trademark risk) | WriteWaraq mark from the Waraq set, no letter W. Test: no W tile in the gate screenshots | P1 |
| CH-2 | Online-service buttons shown disabled | – | Different | `eng/catalog.rs:545-557` (Dictate, Researcher, Translate, Ink to Math, Block Authors, Online Video/Pictures, Add-ins store) | Grey dead buttons look broken | Remove from ribbon, menus and search results | P1 |
| CH-3 | QAT customise arrow | Small ▾ | Different | `ui/chrome/title_bar.rs:245-247` ("…") | – | Own ▾ glyph | P2 |
| CH-4 | QAT below the ribbon | Option | Missing | `docs/ui-parity.md:25` | – | Add | P2 |
| CH-5 | Ribbon right-click menu | Add to QAT, Customize QAT…, Show QAT Below, Customize the Ribbon…, Collapse the Ribbon | Different | `ui/ribbon/context_menu.rs:40-46` | – | Add the two rows | P2 |
| CH-6 | "Share" button | Word: OneDrive | Different | `ui/ribbon.rs:175-186` (opens Export) | Implies a cloud | Rename "Export" / «تصدير» | P2 |
| CH-7 | KeyTips, search (Alt+Q), Ctrl+F1, QAT contents | As Word | OK | `ui/keytips.rs:95-97`; `ui/chrome/search.rs:96` | – | – | – |
| SB-1 | Status bar: proofing icon; right-click Customize Status Bar | Book icon (click → next error); a checklist of ~25 items | Missing | Not found in `ui/chrome/status_bar.rs` | Users look for both | Add the icon (Waraq set) and the menu with toggles kept between runs. Test: a typo shows the error state; unticking Word Count hides it | P1 |
| SB-2 | Page x of y click | Opens the Navigation pane (Pages) | Different | `status_bar.rs:76` runs Go To | – | Toggle the nav pane | P2 |
| SB-3 | Zoom slider | 100% fixed at the centre, linear halves | Different | `status_bar.rs:239-244` (log scale) | Feel | Piecewise linear, snap at 100 | P2 |
| SB-4 | Accessibility status item | "Accessibility: Good to go" | Missing | – | – | Add (runs `file.accessibility`) | P2 |
| SB-5 | Word count, language, view buttons, zoom % click, RTL mirroring | As Word | OK | `status_bar.rs:108-264`; ribbon-ar-light-100.png | – | – | – |
| RL-1 | Ruler margin shading | Clearly darker grey margins | Different | ruler crop of ribbon-en-light-100.png (≈230 vs 255) | Margins hard to see | Darker fill. Test: contrast ≥1.3:1 | P2 |
| RL-2 | Rulers, tab selector, indent markers, vertical ruler | As Word | OK | `ui/canvas/rulers.rs`; `ui/canvas.rs:865-867` | – | – | – |
| NP-1 | Navigation pane: drag a heading to move its section | Yes | Missing | `ui/panes/nav.rs:235-281` | Key outline feature | Drag rows → move section as one undo. Test: drag H2 "B" above "A" | P1 |
| NP-2 | Heading right-click menu (Promote, Demote, New Heading Before/After, Delete, Select Heading and Content, Expand/Collapse All) | Yes | Missing | `ui/panes/nav.rs` | – | Add | P2 |
| NP-3 | Pages tab thumbnails | Pictures of pages | Different | `nav.rs:111-129` (text "Page N") | – | Thumbnails from the renderer | P2 |

## 8. File backstage

| ID | Item | Word behaviour | Status | Evidence | Impact | Fix + acceptance test | Pri |
|---|---|---|---|---|---|---|---|
| BS-1 | Save As page | Name box, type list, Save button beside the location list | Different | `ui/backstage/pages.rs:60-83` (Browse…, Save as Template only) | Format chosen only in the OS dialog | Inline name, type (from `ui/save_types.rs`) and Save. Test: type .odt → Save writes .odt | P1 |
| BS-2 | Print: Copies beside Print | Always | Different | `ui/print_page.rs:292, 321-335` (only when no printer chooser) | Copies hidden | Always show it | P1 |
| BS-3 | Print: Margins choice and "Page Setup" link | Yes | Missing | Not found in `ui/print_page.rs` | Must leave Print | Add both. Test: Narrow changes the preview | P1 |
| BS-4 | Print: One-sided / both sides | Explicit choice | Different | Only in printer settings (`ui/printing.rs:17, 52-56`) | Hard to find | Sides choice bound to duplex | P1 |
| BS-5 | Print: printer picker, Printer Properties | Yes | Unverified | Drawn by WaraqLibs (`ui/print_page.rs:297-299`) | – | Screenshot gate | P1 |
| BS-6 | Print: collate always shown | Yes | Different | `print_page.rs:318-335, 390` | – | Show disabled at 1 copy | P2 |
| BS-7 | Open page: Pinned and Folders | Yes | Different | `ui/backstage/home.rs:303-325` | – | Reuse Home's lists | P2 |
| BS-8 | Info: size, dates, last modified by | Yes | Different | `ui/backstage/pages.rs:101-189` | – | Add from `file.info` | P2 |
| BS-9 | Info: Protect Document menu (Read-Only, Encrypt, Restrict Editing, Mark as Final) | Yes | Different | `pages.rs:155-174` (Encrypt only) | – | Menu | P2 |
| BS-10 | Info: Inspect Document (local) | Yes | Missing | Not found | Hidden data shared | Local inspector | P2 |
| BS-11 | Backstage keytips for Account/Recover | Yes | Missing | `ui/backstage.rs:50-61` | – | Add | P2 |
| BS-12 | Share, Version History | OneDrive (online service) | Not proposed | `ui/backstage.rs:33-46` | – | Keep out | – |
| BS-13 | New, Home recent list, Save, Export (PDF and file types), Close, Options entry, live print preview, page ranges, pages per sheet | As Word | OK | `ui/backstage/new_page.rs:76`; `home.rs:171-240`; `pages.rs:191-216`; `ui/print_page/preview.rs:138-230` | – | – | – |

## 9. Dialogs

| ID | Dialog | Word behaviour | Status | Evidence | Impact | Fix + acceptance test | Pri |
|---|---|---|---|---|---|---|---|
| FD-1 | Font | Font + Advanced tabs; style list; size list; underline style and colour; Double strikethrough; Set As Default…/Text Effects… bottom-left | Different | `ui/dialogs/font.rs:447-560` (one page, Bold/Italic checkboxes, size box only, one Underline checkbox, no default) | Formatting the Word way fails | Word layout. Test: Scale 150% saves `w:w=150`; Set As Default changes Normal | P1 |
| FD-2 | Font dialog in Arabic | Labels right, fields left | Unverified | `font.rs:450-452` uses an egui `Grid`, which doesn't mirror | May not mirror | Screenshot gate in ar; mirror the grid | P1 |
| PD-1 | Paragraph | see §1 | Different | 79.png | – | – | P1 |
| PS-1 | Page Setup: Apply to | Whole document / This section / This point forward | Missing | `ui/dialogs/page_setup.rs:194-239` (Columns has one: `ui/dialogs/dialogs_insert/columns.rs:166-172`) | Margins change one section only | Add the scope. Test: Whole document changes every section | P1 |
| PS-2 | Page Setup: header/footer distance, section start, Line Numbers…, Borders…, Set As Default | Yes | Missing | `page_setup.rs:194-239` | – | Add. Test: Header 1 cm saves `w:header=567` | P1 |
| PS-3 | Page Setup: Multiple pages (Mirror, 2 per sheet, Book fold) | Yes | Different | `page_setup.rs:139` (`pages: None`) | – | Map. Test: Book fold round-trips | P2 |
| FR-1 | Find: direction, Sounds like, All word forms | Yes | Different | `ui/dialogs/find_replace.rs:52-104` | Can't search up | Add direction to `edit.findNext`. Test: Up finds the previous match | P1 |
| FR-2 | Find/Replace: Format… (font, paragraph, style, highlight) | Yes | Missing | `find_replace.rs:91-104` | Common in Word | Format criteria. Test: find Bold selects bold runs only | P1 |
| FR-3 | Go To targets | Page, Section, Line, Bookmark, Comment, Footnote, Endnote, Field, Table, Graphic, Equation, Object, Heading | Different | `find_replace.rs:44-50` (Page, Bookmark) | – | Add kinds. Test: Go To Section 2 | P1 |
| FR-4 | Special menu (^p, ^t …) | Yes | Unverified | engine has the codes (`eng/cmd/find_pattern.rs:1`); menu in WaraqLibs | – | Screenshot gate | P2 |
| IT-1 | Insert Table: AutoFit radios and "Remember dimensions" | Yes | Different | `ui/dialogs/simple_forms.rs:83-101` | – | Add. Test: AutoFit to window → 100% pct width | P1 |
| TP-1 | Table Properties: tabs Table/Row/Column/Cell/Alt Text, Previous/Next, Options…, Borders and Shading…, percent | Yes | Different | `ui/dialogs/forms.rs:480-551` (one tall page) | Tall, no Alt Text | Tabs; ≤600 px. Test: Alt Text saves `tblCaption` | P2 |
| SV-1 | Save prompt | Save (default) / Don't Save / Cancel; RTL mirrored | Unverified | `ui/app/files.rs:156-161`; layout in WaraqLibs; `docs/word-parity.md` says "order comes from the shared library" | Wrong button = lost work | Order Save, Don't Save, Cancel; Enter = Save; Esc = Cancel. Test: gate screenshot en/ar + key test | P1 |
| AK-1 | Access keys (&-letters) in dialogs | Every label and button | Missing | Not found (searched `mnemonic`, `access_key`, `AccessKey`, `tl!("&`) | Keyboard users slowed | Access-key support in WaraqLibs labels. Test: Alt+B in Paragraph focuses Before | P1 |
| BD-1 | Borders and Shading: Apply to Cell/Table, Options…; Page Border Art and 4 scopes; Shading pattern | Yes | Different | `ui/dialogs/dialogs_para.rs:498-589` | – | Add | P2 |
| HY-1 | Hyperlink: existing file, place in document, new document, e-mail; ScreenTip | Yes | Unverified (part) | `ui/dialogs/link.rs:35` | – | Gate | P2 |
| SY-1 | Symbol: "from" list, Shortcut Key…, AutoCorrect… | Yes | Different | `ui/dialogs/dialogs_insert/symbol.rs:555-660` | – | Add | P2 |
| WC-1 | Word Count: Close only | Yes | Different | `ui/dialogs/dialogs_view.rs:130-135` (Close + Cancel) | – | One button | P2 |
| ST-1 | Create/Modify Style: type, Based on list, Following style, preview, Format ▾, colour picker | Yes | Different | `ui/dialogs/style_forms.rs:138-165, 275-279` (hex colour box, free-text Based on) | Hard to use | Word layout | P2 |
| BN-1 | Numbering library: Arabic formats (أ ب ت, ١ ٢ ٣, Abjad); Define New Number Format…; Set Numbering Value… | Yes | Different | `ui/ribbon/home.rs:430-446` (7 Latin formats); not found: "Define New Number Format" | Arabic users can't number in Arabic | Add the formats and dialogs. Test: «١.» saves `numFmt=arabicIndic` | P1 |
| PN-1 | Page Number Format: Arabic/Hindi/Abjad, chapter number | Yes | Different | `ui/dialogs/dialogs_layout/page.rs:383-411` | Same as BN-1 | Add | P2 |
| DT-1 | Date and Time: Arabic + Hijri formats | Yes | Different | `ui/dialogs/dialogs_insert/date_time.rs:108-137` (Portuguese-Brazil and English-US only) | Arabic users | Languages from installed list, Arabic + Hijri | P2 |
| XR-1 | Cross-reference: numbered item, footnote, endnote; "Insert as hyperlink" | Yes | Different | `ui/dialogs/dialogs_refs/cross_ref.rs:95-167` | – | Add | P2 |
| OP-1 | Options › Save: AutoRecover minutes, default format, default folder, embed fonts | Yes | Different | `ui/options.rs:455-487` | – | Add | P2 |
| OP-2 | Customize Ribbon/QAT inside Options, OK/Cancel, ▲/▼, Import/Export | Yes | Different | `ui/dialogs/dialogs_ribbon.rs:188-332, 650` | – | Add | P2 |
| WM-1 | Watermark: picture, font, size, colour, semitransparent | Yes | Different | `ui/dialogs/simple_forms.rs:103-118` | – | Add | P2 |
| EL-1 | Envelopes/Labels: Print, Options, preview | Yes | Different | `ui/dialogs/dialogs_layout/print.rs:60-196` | – | Add (no e-postage: online service) | P2 |
| BR-1 | Breaks menu: icon + one-line description per item | Yes | Different | `ui/ribbon/layout.rs:112-120` | – | Add | P2 |
| DL-OK | Columns, Bookmark, Caption, Index, TOC, Footnote and Endnote, Tabs, AutoCorrect | As Word (small gaps: AutoMark…, Symbol… in footnotes) | OK | `columns.rs:157-225`; `bookmarks.rs:62-131`; `dialogs_refs/*`; `dialogs_notes.rs:119-215` | – | – | – |

## 10. Tables, pictures, references and review

| ID | Item | Word behaviour | Status | Evidence | Impact | Fix + acceptance test | Pri |
|---|---|---|---|---|---|---|---|
| OB-1 | Bring Forward / Send Backward | Change the stacking order; also Bring to Front / Send to Back / In Front of / Behind Text | Broken | `eng/cmd/objects/specs.rs:281-282` set `wrap` to In Front/Behind; the model's `z` (`crates/doc/src/para/float.rs:225-228`) is never changed | Objects jump out of the text flow | Change `z` (relativeHeight); add the four commands. Test: the order survives a .docx round-trip | P1 |
| OB-2 | Layout Options button beside a selected picture | Yes (wrap gallery, Move with text / Fix position) | Missing | Not found in `ui/objects*`, `ui/canvas*` | Wrapping hard to find | Floating button at the top-right, own icon. Test: click → Square | P1 |
| OB-3 | Handles, rotate, Shift aspect, alignment guides, crop, wrap modes, alt text | As Word | OK | `ui/objects.rs:1-18, 652-662, 1157`; `ui/ribbon/arrange.rs:14-22` | – | – | – |
| TB-1 | Grid picker, Tab adds a row, resize by drag and ruler, move/resize handles, + insert on hover, repeat header, can't-split rows, sort, formula, RTL column order | As Word | OK | `ui/table_mouse.rs:1-7`; `eng/cmd/text/enter_tab.rs:177`; `crates/layout/src/table.rs:632-635` | – | – | – |
| RV-1 | Markup views | Simple Markup (bar in the margin), All Markup, No Markup, Original | Missing (Simple, Original) | `ui/ribbon/review.rs:104-113` | Word's default view is Simple | Add both. Test: Simple shows the final text and a red bar | P1 |
| RV-2 | Comments in balloons, reply, resolve; footnotes, TOC, captions, cross references, page numbers | As Word | OK | `ui/canvas/balloons.rs`; references commands | – | – | – |

## 11. File formats (.docx round trip and others)

| ID | Item | Word behaviour | Status | Evidence | Impact | Fix + acceptance test | Pri |
|---|---|---|---|---|---|---|---|
| FF-1 | Real-world .docx corpus | – | Missing | `docs/gaps.md:88`; `docs/file-format-parity.md:76` (~65% fidelity estimate; synthetic fixtures only) | Users' real files may lose content | Commit 50+ real files (Word en/ar, Google Docs, LibreOffice), round-trip, compare XML and page images in CI. Test: 0 lost paragraphs/images; page count equal | P0 |
| FF-2 | Unknown elements/attributes inside stories, styles, numbering | Kept | Broken | Dropped on save (`docs/file-format-parity.md:282-291`); unknown parts are kept (`crates/docx/tests/it/passthrough.rs`) | Silent data loss | Keep unknown children as opaque XML. Test: a w14/w15 attribute survives a round trip | P0 |
| FF-3 | .doc save | Word saves .doc | Missing | `docs/file-format-parity.md:81` (read partial, no write) | Legacy users | Offer Save As .docx with a clear note, or write .doc | P1 |
| FF-4 | .rtf (~50%), PDF open, 3D models, sub-documents, fitText, legacy form fields (doc contradicts itself) | – | Different | `docs/file-format-parity.md:84, 83, 126-157` | – | Track separately | P2 |
| FF-5 | Styles, numbering, sections, first/even headers, fields, tables, images, text boxes, equations, comments, tracked changes, content controls, footnotes, themes, bidi (`w:bidi`, `w:rtl`, `bidiVisual`) | Kept | OK | `crates/docx/tests/it/roundtrip.rs:260-1675`; `tests/it/bidi.rs` | – | – | – |
| FF-6 | Arabic spelling | Built in | Different | Downloaded language pack, not built in (`docs/gaps.md:103`; `eng/packs/store.rs:17`) | Arabic squiggles absent offline | Ship the Arabic dictionary with the installer (own hosting) | P1 |

---

## Counts (rows in the area tables §1–§11; the Top-20 list is a summary, not counted again)

138 rows in all.

| Priority | Rows |
|---|---|
| P0 | 8 |
| P1 | 47 |
| P2 | 59 |
| No priority (OK, fixed or not proposed) | 24 |

| Status | Rows |
|---|---|
| Different | 69 |
| Missing | 24 |
| Broken | 6 |
| Unverified | 8 |
| Fixed-0.20.9 (full or part) | 7 |
| OK | 23 |
| Not proposed (online service) | 1 |

(Counted by script on this file. "Fixed-0.20.9 (part)" rows also carry their open priority.)

## What could not be verified

1. **The program was not run.** Every runtime claim comes from code and screenshots. The 0.20.9 fixes have no CI build yet.
2. **Dialog layouts drawn by WaraqLibs** (not in this repo): Paragraph, Page Setup, Find/Replace, Tabs, Columns, Hyperlink, the Save prompt and dialog footers. Only 79.png was available.
3. **The pagination gap (PG-1)**: there was no owner file to reproduce it. The root cause is a ranked list of suspects, not a confirmed bug.
4. **Header/footer at runtime (HF-1)**: the code paths look complete. Only the owner can confirm what "doesn't work" meant once the 0.20.9 tab ships.
5. **Word's own behaviour** was not checked on a live copy of Word in these places:
   - The exact zoom at which Word tiles pages side by side (PG-4).
   - Whether clicking "Page x of y" opens the Navigation pane (SB-2).
   - The exact pixel sizes in RB-1.
   - Word for Windows line metrics against our hhea rule (SP-1b). This needs PDFs printed from Word.
6. **The local clone `C:\w\writewaraq` is 10 days stale.** The audit used a fresh copy of main at cd235a1.
