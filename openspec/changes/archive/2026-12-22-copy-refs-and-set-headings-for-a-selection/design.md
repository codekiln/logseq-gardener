## Context

`\t` and the priority keys already act on a visual selection: the key runs `:Lsg task` or `:Lsg priority` with the selection's lines, and the server command takes a `range` and edits every block that has a line of its own in it, in one edit. Copying references and setting headings were the selection actions of Logseq's menu still missing.

Logseq 0.10.15 shows this menu for a selection of blocks ([`custom-context-menu-content` in `content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L32-L74)):

- "Copy block refs" copies one `- ((id))` line for each selected block, indented with a tab for each level below the first, with a blank line between the lines ([`copy-block-refs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1016-L1051)).
- "Copy block embeds" copies one `{{embed ((id))}}` line for each block, with a blank line between them ([`copy-block-embeds`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1053-L1064)).
- Both write an `id::` line on each block that has none.
- The heading row offers `H1` to `H6`, `Auto` and none. In a Markdown page a level becomes `#` marks before the block's text, `Auto` becomes `heading:: true`, and none takes both away ([`set-heading-aux!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3822-L3862)).

## Goals / Non-Goals

**Goals:**

- The clipboard holds what Logseq's menu copies, so pasting into Logseq Desktop or another page gives the same result.
- A heading on many blocks is one edit and one undo step.
- The heading key is easy to tell apart from `\h`, which opens the pages under the current page.

**Non-Goals:**

- Background colour, the other row of Logseq's menu. Neovim shows no block background, so the row would write a property the person can't see.
- Org-mode headings. `lsg` reads Markdown gardens.

## Decisions

### `\yr` and `\ye` copy Logseq's text exactly

The references keep Logseq's tabs and blank lines, and Logseq's way of counting levels, even where it looks odd: in a selection with no top-level block, each line keeps its block's depth. Matching the text means a paste into Logseq Desktop makes the same blocks it would make from Logseq's own copy. In Neovim the unnamed register holds the references as whole lines, so `p` puts them below the cursor as new blocks; the embeds stay characterwise, because Logseq writes them without a dash, for a paste into a block's text.

Alternatives considered: one line per block without the blank lines, which reads better in Neovim but would differ from Logseq's paste.

### The heading key is `\H`

`\h` opens the pages under the current page, and lesson 03 of the book uses it, so `h` is taken. `\H` keeps the mnemonic, **H**eading, and Shift tells it apart from `\h`, as `\P` sits beside `\p`. A count from 1 to 6 sets that level, so `2\H` writes `## `, the way a count tells many Vim commands how much; without a count, `vim.ui.select` lists `H1` to `H6`, `Auto` and `None`, as Logseq's menu does. The logseq-to-LazyVim rule turns a Logseq menu into a picker, and the count is a shortcut for the common case.

Free keys considered: `\#`, which recalls Markdown's `#` marks but needs Shift too and reads poorly in which-key; `\e`, `\d`, `\g` and other free letters, which have no mnemonic for a heading.

### `lsg.setHeading` follows Logseq's cases

The server reads a block's heading from its `heading::` property first, then from its `#` marks, as Logseq does. Then:

- A level writes `#` marks before the text, after the bullet and before a task marker, in place of any marks there, and removes a `heading::` line.
- `Auto` writes `heading:: true` after the block's other properties, or in place of its `heading::` line, and removes the marks.
- None removes the marks and the `heading::` line.

A block that has the heading already stays as it is. A level skips a block whose first line holds no text, such as a code fence, because `#` marks there would break it. Logseq keeps a `heading:: 3` line when it changes the block's marks to `##`; lsg removes the line, so the page shows one heading.

## Risks / Trade-offs

- [Blank lines between pasted references] → They are what Logseq copies, and Logseq reads a page with blank lines between blocks the same way.
- [`\H` needs Shift] → The mnemonic is worth it, and `heading` in `keys` changes it.

## Open Questions

None.
