# Word parity checklist (0.20.9)

Statuses:

- **Tested**: an automated test for the behaviour runs in CI on this build.
- **Present**: the feature exists in the code; it has not been checked by hand against Word for this build.
- **Partial**: works, with the difference named.
- **Missing**: not there.

The program is not run by hand on the build machine, so nothing here is a hands-on comparison with Word.

## Editing

| Word feature | Status | Note |
|---|---|---|
| Typing, selection, caret keys | Present | |
| Cut, copy, paste, paste options | Present | Paste icons in the right-click menu are placeholders until distinct ones are drawn |
| Undo, redo | Present | |
| Format painter, clipboard pane | Present | |
| Right-click menu with icons and mini toolbar | Partial | No "Continue Numbering" or "Set Numbering Value"; underlined access keys show on Alt only |

## Character and paragraph formatting

| Word feature | Status | Note |
|---|---|---|
| Font, size, bold, italic, underline, colour, highlight | Present | |
| Alignment, indents, direction (RTL/LTR) | Present | |
| Spacing Before/After down to 0, 6 pt steps | Tested | A typed value now replaces automatic spacing |
| Line spacing: Single, 1.5, Double, Multiple, At least, Exactly | Present | |
| Paragraph dialog laid out as Word | Partial | Needs the shared dialog library (WaraqLibs) |

## Pagination and page setup

| Word feature | Status | Note |
|---|---|---|
| Text runs to the top of the next page, no gap | Tested | Includes paragraphs with space before |
| Widow/orphan control, keep with next, page break before | Present | |
| Margins, paper size, orientation, columns | Present | |
| Sections and section breaks | Present | |

## Ruler

| Word feature | Status | Note |
|---|---|---|
| Drag margins and indent markers, live change | Present | |
| Dashed guide line across the page with position while dragging | Present | New; no automated test of the drawing |
| Right-to-left mirroring | Present | |

## Header and footer

| Word feature | Status | Note |
|---|---|---|
| Double-click to edit, close | Present | |
| Header & Footer tab | Tested | New; Previous/Next section, "Header from Top" not on the tab |
| Different first page, odd and even pages, link to previous | Present | |
| Page numbers and number format | Present | |
| Saved to and read from .docx | Present | |

## Tables, lists, styles

| Word feature | Status | Note |
|---|---|---|
| Insert, resize, borders, shading, merge, sort, formulas | Present | |
| Bullets, numbering, multilevel | Present | |
| Styles gallery, create, modify, manage | Present | |

## Review and search

| Word feature | Status | Note |
|---|---|---|
| Find, replace, go to | Present | Dialog button row differs from Word (shared library) |
| Track changes, accept, reject, compare | Present | |
| Comments and replies | Present | |
| Spelling, thesaurus, word count | Present | |
| Translate | Missing | Shown disabled in the right-click menu |

## Print and files

| Word feature | Status | Note |
|---|---|---|
| Print, print preview, export PDF | Present | |
| Open and save .docx, templates, recovery | Present | |
| Save prompt: Save, Don't Save, Cancel | Partial | Order comes from the shared library (WaraqLibs) |
