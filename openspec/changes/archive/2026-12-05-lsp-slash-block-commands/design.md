## Context

Since [PR #921 — complete Logseq's / commands, such as /Today and /Underline](https://github.com/codekiln/logseq-gardener/pull/921), `lsg lsp` answers completion after a `/` with Logseq's commands that write text. Each item's `textEdit` replaces the typed `/…`. `lsg.cycleTask` and `lsg.setPriority` plan an edit to a block's first line in the SDK, from the indexed document.

In Logseq 0.10.15, the headings, task markers and priorities clear the typed command and then rewrite the block ([`->marker`, `->priority` and `->heading`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L84-L140)). `set-marker` replaces the marker at the start of the block's text, after any heading marks, or writes one there. `set-priority` writes `[#A]` after the marker. `set-markdown-heading` replaces the leading `#` marks and the white space after them, or writes them before the text ([source](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L576-L650)). The markers come in the order of the garden's `:preferred-workflow`: `LATER`, `NOW`, `TODO`, `DOING` for `:now`, and `TODO`, `DOING`, `LATER`, `NOW` otherwise, then `DONE`, `WAITING` and `CANCELED`.

## Goals / Non-Goals

**Goals:**

- `/todo`, `/a` and `/h2` in Neovim change the block as Logseq does, wherever the cursor is in the block, with no change to codekiln's configuration.

**Non-Goals:**

- `/Deadline` and `/Scheduled`, which open a date picker in Logseq. Completion after `SCHEDULED: <` already offers dates.
- `/Calculator` and `/Code block`, which write a block of several lines.
- `/Number list` and `/Number children`, which write a `logseq.order-list-type:: number` property.
- A `CLOCK:` line when `/DOING` or `/NOW` starts a task. Logseq writes it when the block is saved; `lsg.cycleTask` writes it today.

## Decisions

### Plan the edit on the text without the typed command

Logseq removes the typed command before it changes the block. The SDK does the same: it cuts the typed `/…` out of the buffer's text, finds the block whose bullet starts last at or before the cursor, and plans the edit with the functions `lsg.cycleTask` and `lsg.setPriority` use. The edit is then placed back in the buffer's text. An edit before the typed command keeps its offsets. An insertion where the typed command starts, or after only white space, goes into the item's own text in the command's place, as on an empty block `- /done`. That keeps the item's `textEdit` and its `additionalTextEdits` apart, as LSP asks.

`completions_in` takes the buffer's text for this. Without it, the commands that change the block are left out, as the commands that write a day are left out without the local time.

### Leave out a marker or a priority where it cannot go

A block whose first line is a property, or the start of a code block, a quote, a table or an Org block, holds no text for a marker, so `lsg.cycleTask` refuses it. The completion leaves `TODO` and `A` out there. A heading goes before any first line, as Logseq writes it.

### Accept digits after the first letter

`/h2` needs a digit. The `/` context now takes a letter followed by letters and digits. A `/` followed by a digit, as in a date such as `/2026/12`, still opens no menu.

### Rank `TODO` before `Today` for `/tod`

The fuzzy ranking shared with the block commands prefers the shorter match, so `/tod` lists `TODO` first and `Today` second. `/toda` lists `Today` first.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and `blink.cmp`, a release build of this branch, on an unsaved page of the encode garden:

- After `- buy pears /todo` the menu listed `blink.cmp`'s `todo` snippet first and `TODO` from `lsg lsp` second. Accepting `TODO` gave `- TODO buy pears `, still in insert mode.
- After `- TODO buy pears /a` the menu listed `A` first. Accepting it gave `- TODO [#A] buy pears `.
- With `- Pears` above, `  more about pears /h2` on the next line listed `h2` first. Accepting it gave `- ## Pears` on the first line and removed `/h2`.
- After `- /done`, accepting `DONE` gave `- DONE `.
- After `/todo` on the line below `- id:: 1` the menu held no `TODO` from `lsg lsp`.
- No file was written.

On the encode garden, 50 completion requests after `/todo` took 0.06 ms at the median and 0.09 ms at the 95th percentile on a one-line page, and 2.92 ms and 3.59 ms at the end of the garden's largest page. A first build that read the page once for each command took 45 ms there.

## Risks / Trade-offs

- [The cursor stays where the `/` was, while Logseq moves it to the end of the block] → In Neovim the cursor stays in the text the person was typing, which is where they continue.
- [An edit planned on text with two spaces where the typed command was, such as `- buy /todo pears`, leaves both spaces] → Logseq trims the block's text on save; the extra space is harmless in Markdown.

## Resolved Questions

### 1 - Should `/DOING` write a `CLOCK:` line, as Logseq does when the block is saved?

Not in this change. `lsg.cycleTask` writes the line today, and a completion item that writes into the `:LOGBOOK:` drawer would need a second edit further down the block.

## Open Questions

None.
