## Context

[Issue #1752](https://github.com/codekiln/logseq-gardener/issues/1752) reported that `mise run parity:pages` on logseq-encode-garden found 161 pages that Logseq 0.10.15 has and that `lsg lsp` completion did not offer among its first ten items. The pages fell into groups: short namespace names such as `19/9/4` and `Music/Note/2/D`, names with accents such as `Person/Simon Späti`, names with underscores such as `AI_ES_WS_01`, and names such as `)` and `MacOS `.

Evidence, gathered on 2026-12-29:

- `mise run parity:menu` asked the Logseq 0.10.15 desktop app's `[[` menu for 22 of the names. It listed 19 of them first, `Logseq/v/2/0`, `Logseq/Entity` and `Ableton/Live` second, `1/9/9` twelfth, and `MacOS ` as `MacOS`.
- Logseq's [`page-search` component](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L105-L148) lists the typed text as a row of its own whenever no found name equals it: first, or second when the first found name starts with the typed text. The row reads `New page` only when no page has that name ([same file, `item-render`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L150-L167)); otherwise it shows the existing page.
- Logseq's [search](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search.cljs#L136-L157) drops spaces, brackets, slashes, underscores and parentheses from the typed text before it asks Fuse.js for the best 100 names. `19/9/4` becomes `1994`, which `1994` and other names match better, and `)` becomes empty, which finds nothing. lsg's port gives the same results, so the pages were missing from both searches. Logseq offered them through the row.
- The names that remained after the fix come from Markdown files outside `pages/` and `journals/`. Some sit in `tools/`, which git ignores and which holds a nested repository; lsg leaves those out on purpose, as [Issue #252](https://github.com/codekiln/logseq-gardener/issues/252) decided. Others, `README` and a report under `assets/`, are tracked files that `lsg publish` reads but `lsg lsp` does not.

## Goals / Non-Goals

**Goals:**

- Typing a page's whole name after `[[` or `#` offers the page wherever Logseq's menu shows it.
- `mise run parity:pages` counts as a miss only a page that Logseq's menu shows among its first ten items and lsg does not.

**Non-Goals:**

- Read tracked Markdown files outside `pages/` and `journals/` in `lsg lsp`, as `lsg publish` does. That change touches the index's file list, buffers and file watching, so it has an issue of its own: [Issue #1761](https://github.com/codekiln/logseq-gardener/issues/1761).

## Decisions

- **List the page the typed text names, in the place Logseq's menu lists the typed text.** `typed_row_place` in `page_search.rs` returns that place from the names `menu_order` gave, or nothing when the typed text is blank or a found name equals it. Completion looks the typed text up among the page names it already holds, and inserts that page there. This answers each group with one rule taken from Logseq's code. Changing the search to keep slashes or underscores would make lsg's search differ from Logseq's for every query.
- **Keep leaving out the row for text that names no page.** That row is Logseq's `New page` row; an editor keeps the typed text, so it adds nothing.
- **Leave out the page being edited from the row too.** Logseq's menu would show it there, but `get-matched-pages` removes the page being edited from the search to prevent a page linking to itself, and lsg keeps that intent.
- **Leave out the row when the journal for the typed date already comes first.** That candidate is the same page.
- **Count two kinds of page apart in `parity:pages`.** A page completion offers past the first ten items is ranked by lsg's port of Logseq's menu order, which the Fuse.js fixture tests check; Logseq ranked `1/9/9` twelfth too. A page whose only file is outside `pages/` and `journals/` and outside what a fresh checkout would hold is one lsg leaves out by design. The harness also trims names, because Logseq's menu trims them.
- **Click "Choose a folder" in `parity:menu` without waiting for navigation.** On a large garden the parse holds up navigation past the click's 30-second limit; the loop after the click already waits for the parse.

## Risks / Trade-offs

- [A future ranking bug could hide in the "past the first ten" group] → The report lists each such page by name, `mise run parity:menu` checks one in the app, and the menu order has fixture tests made with Fuse.js itself.
- [A page from a nested repository or ignored file that another page also links would be counted apart] → The group only takes pages completion did not offer at all, and links make the page known to lsg, so completion offers it.
