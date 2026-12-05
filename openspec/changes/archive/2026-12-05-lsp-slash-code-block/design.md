## Context

Since [PR #921 — complete Logseq's / commands, such as /Today and /Underline](https://github.com/codekiln/logseq-gardener/pull/921), `lsg lsp` answers completion after a `/` with Logseq's commands that write text where the `/` was, such as `/Query`, with the cursor at an offset in the text. The server sends such an item as a snippet when the client takes snippets, and leaves out of each later line the indent of the cursor's line, which the client adds. The `<` block commands from [PR #917 — complete Logseq's < block commands, such as <query and <src](https://github.com/codekiln/logseq-gardener/pull/917) already write lines this way.

In Logseq 0.10.15, `/Code block` inserts three backticks, a line break, three backticks and a line break, with the cursor after the first backticks. `/Calculator` inserts `` ```calc ``, an empty line and the closing backticks, with the cursor on the empty line ([`commands-map`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L280-L306)). Both have the type `block`, so Logseq writes a line break first when the cursor does not start a line ([`handle-step :editor/input`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L502-L513)).

## Goals / Non-Goals

**Goals:**

- `/code` and `/calc` in Neovim write the same blocks Logseq writes, at the right indent, with no change to codekiln's configuration.

**Non-Goals:**

- Choosing the code block's language from a list, which Logseq does in its code editor.
- Evaluating a `calc` block.

## Decisions

### Write the lines at the block's indent

Each line after the first starts with the indent Logseq uses for a block's later lines: the line's indent, and two spaces more when the line holds the bullet. The `/` starts a line when only the line's indent, or its indent and `- `, comes before it. Otherwise the text starts with a line break and that indent, so the fence opens on a line of its own.

### Move text after the command to the next line

Logseq's `Code block` text ends with a line break, so text after the cursor follows the closing fence on a line of its own. Text after a `calc` block's closing fence would make the fence no fence, so `Calculator` does the same. That text goes on the line after the block, at the block's indent, without the white space that came before it.

### Offer the commands only with the buffer's text

The indent comes from the cursor's line. Without the buffer's text the server leaves both commands out, as it does for the commands that change the block.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and `blink.cmp`, a release build of this branch, on an unsaved page of the encode garden on 2026-12-05:

- After `- /code` the menu listed `Code block` first. Accepting it gave `` - ``` `` and `` ``` `` two spaces past the bullet, with the cursor after the opening backticks, still in insert mode.
- After `\t- sum /calc` the menu listed `Calculator` first. Accepting it gave `\t- sum `, then `` \t  ```calc ``, an empty line `\t  ` with the cursor at its end, and `` \t  ``` ``.
- After `- /code` followed by ` tail`, the closing fence was followed by the line `  tail`.
- No file was written.

On the encode garden, 50 completion requests after `/calc` took 0.04 ms at the median and 0.11 ms at the 95th percentile on a one-line page, and 2.90 ms and 3.69 ms at the end of the garden's largest page.

## Risks / Trade-offs

- [The space before a `/` that follows text stays at the end of that line] → Logseq keeps it too, and Markdown ignores it.

## Resolved Questions

### 1 - Should `Calculator` put text after the command right after the closing fence, as Logseq's string join does?

No. A closing fence followed by text on its line no longer closes the block, so the text moves to the next line, as it does for `Code block`.

## Open Questions

None.
