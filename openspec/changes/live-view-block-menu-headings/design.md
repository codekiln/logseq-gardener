**Decision:** The browser's script draws Logseq's heading row at the top of the block menu and the selection menu. Each button sends the edit request's new `heading` action with the heading it names, and `lsg lsp` writes the heading on every selected block in one edit, with the same rules it uses for Neovim's heading code action. In the block menu, the button for the block's current heading is turned off once the block's text arrives.

## Context

Logseq 0.10.15 starts both block menus with `ui/menu-heading` ([`ui.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/ui.cljs#L1174-L1210), [`content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L32-L40)): a row of eight icon buttons, `H1` to `H6`, Auto heading and Remove heading. The block menu passes the block's heading, so the button for it is turned off; the selection menu passes none, so no button is turned off. A button calls `set-heading!` or `batch-set-heading!` ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3822-L3885)). In a Markdown page a level writes `#` marks before the block's text, Auto writes `heading:: true`, and Remove takes both away. A block that has the heading already is left as it is.

`lsg lsp` already plans these edits for Neovim in `headings.rs`: `GardenIndex::set_headings` for the blocks of a range, with a test for each case of `set-heading-aux!`. The live view's edit request already takes actions on the request's block and the other selected blocks with `lines`, such as `number-list` and `card` ([PR #2349](https://github.com/codekiln/logseq-gardener/pull/2349)), and answers `landed` without an edit when nothing changes.

## Goals / Non-Goals

**Goals:**

- A Logseq user finds the heading row where Logseq has it, and each button writes the text Logseq writes.
- Setting the heading of several selected blocks is one undo step in Neovim.

**Non-Goals:**

- The color row, Make a Template and Copy as, which are [Issue #2373](https://github.com/codekiln/logseq-gardener/issues/2373), [Issue #2374](https://github.com/codekiln/logseq-gardener/issues/2374) and [Issue #2375](https://github.com/codekiln/logseq-gardener/issues/2375).
- Org-mode pages. The live view edits Markdown pages, as the rest of the block menu does.

## Decisions

### Plan the edits with the heading code that Neovim uses

The SDK gets `set_headings_at`, which takes a page's text and the starts of the selected blocks, as `toggle_number_list_at` does for the number list, and returns the same `HeadingSteps` as `GardenIndex::set_headings`. Both call the same `heading_step`, so the browser and Neovim write the same text. Writing the heading in the browser's script was rejected: it would repeat the rules of `set-heading-aux!` in a second language.

### One `heading` action with the heading in the request

The edit request takes `action: "heading"` with `heading`: `1` to `6`, `auto`, or `none`, read by `Heading::from_word`. One action with a value keeps the request's list of actions short; eight actions named `heading-1` and so on were rejected.

A block that has the heading already, or whose first line holds no text for `#` marks, such as a property or the start of a code block, is left as it is, as `set_headings` leaves it. When no selected block changes, the answer is `landed` without an edit, as Logseq changes nothing.

### Turn off the current heading's button after the block's text arrives

The block menu opens at once, then asks `/_lsg/live/block` for the block's text, and turns off the button for the heading the text names: `heading:: true` for Auto, a level for `heading:: 2` or for `#` marks, and Remove heading when the block has none. This is the order `heading_step` reads them in. The rendered page can't tell Auto from a level, since both draw an `<h1>` to `<h6>` element, so the script reads the text. Until the answer comes every button works, and choosing the current heading changes nothing.

### Show the row as text buttons, reachable from the keyboard

Logseq's buttons are icons from its icon font, which the site doesn't load. The row shows `H1` to `H6`, `Auto` and a struck-through `H`, each with Logseq's title as its tooltip and label: Heading 1, Auto heading and Remove heading. The row is one stop for `Up` and `Down`, and `Left` and `Right` move between its buttons, so the menu's items stay one key apart.

### Logseq parity rule

The row edits blocks of a page the view already shows and decides no page that `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [The block's text arrives after the menu opens.] → Until then the current heading's button works, and choosing it changes nothing, so the only cost is a button that is briefly on.
- [A plugin item and the heading row are built in the same script by two pull requests at once.] → The row sits above the item list and the menu's keys treat it as one item, so the plugin items at the end of the list are unaffected.
