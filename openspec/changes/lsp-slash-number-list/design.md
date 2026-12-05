## Context

Since [PR #926 — complete Logseq's / commands that change the block, such as /TODO, /A and /h2](https://github.com/codekiln/logseq-gardener/pull/926), `lsg lsp` answers completion after a `/` with the commands that change the block. The SDK cuts the typed `/…` out of the buffer's text, plans an edit on the block that holds it, and the server sends the edit as `additionalTextEdits`. [PR #931 — complete Logseq's /Scheduled and /Deadline commands](https://github.com/codekiln/logseq-gardener/pull/931) added an edit that writes a line after the block's first line.

In Logseq 0.10.15, `/Number list` removes the typed command and toggles the block's `logseq.order-list-type` property ([`commands-map`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L254-L259), [`:editor/toggle-own-number-list`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/events.cljs#L950-L960)). A block whose property is `number` loses it; any other block gets `number`. Logseq writes a new property after the block's other properties, or right after the first line when the block has none ([`insert-property`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L226-L316)), and removes the property's line ([`remove-property`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L336-L351)).

## Goals / Non-Goals

**Goals:**

- `/num` in Neovim numbers a block, or stops numbering it, as Logseq does, with no change to codekiln's configuration.

**Non-Goals:**

- `/Number children`, which toggles the property on each child block. A completion item carries one edit beside the typed command today, and that command needs one per child.
- Showing numbers in Neovim.

## Decisions

### Toggle by the block's own property lines

The block's property lines are the property lines right after its first line, with any `SCHEDULED:` or `DEADLINE:` line before them, and the first line itself when it is a property. A line of `logseq.order-list-type` among them decides the toggle: the value `number` removes the line with its line break, and another value is replaced by `number`. Without that key, the new line goes after the last property line, or after the first line, at the first line's indent plus two spaces. Keys match without regard to letter case, as Logseq stores them. A nested block's property belongs to that block.

### Leave the command out on a first line with no text

Logseq writes the property as the first line of an empty block, and hides it while the block is edited. In Neovim the cursor would stay after the property, so text typed next would join its value. The completion leaves `Number list` out when the first line has no text once the typed command is removed, as it does for `Scheduled`.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and `blink.cmp`, a release build of this branch, on an unsaved page of the encode garden on 2026-12-05:

- After `- step one /num` the menu listed `Number list` first, with the detail `logseq.order-list-type:: number`. Accepting it gave `- step one ` and then `  logseq.order-list-type:: number`, still in insert mode.
- Above `  id:: …` the property went after the `id::` line.
- Above `  logseq.order-list-type:: number`, accepting it removed that line.
- On a nested block `\t- step two`, the property went to `\t  logseq.order-list-type:: number`.
- After `- /num` the menu held no `Number list`.
- No file was written.

On the encode garden, 50 completion requests after `/num` took 0.06 ms at the median and 0.11 ms at the 95th percentile on a one-line page, and 2.95 ms and 3.49 ms at the end of the garden's largest page.

## Risks / Trade-offs

- [A block whose property lines come after other text, which Logseq does not read as properties, gets a second property line] → The SDK reads only the lines right after the first line, where Logseq writes properties.

## Resolved Questions

### 1 - Should `/Number list` on an empty block write the property as the first line, as Logseq does?

No. Logseq hides the property while the block is edited, and Neovim shows it with the cursor after it. The command is left out on an empty block, and the writer types the text first.

## Open Questions

None.
