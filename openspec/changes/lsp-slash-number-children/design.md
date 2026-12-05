## Context

Since [PR #926 — complete Logseq's / commands that change the block, such as /TODO, /A and /h2](https://github.com/codekiln/logseq-gardener/pull/926), `lsg lsp` answers completion after a `/` with the commands that change the block. The SDK cuts the typed `/…` out of the buffer's text, plans an edit on the block that holds it, and the server sends the edit as `additionalTextEdits`. A candidate carries one such edit in `Candidate::block_edit`. [PR #936 — complete Logseq's /Number list command](https://github.com/codekiln/logseq-gardener/pull/936) toggles `logseq.order-list-type:: number` on that block.

In Logseq 0.10.15, `/Number children` removes the typed command and passes the block's children one level down to `toggle-blocks-as-own-order-list!` ([`commands-map`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L254-L259), [`:editor/toggle-children-number-list`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/events.cljs#L966-L968)). When any of them has the value `number`, the property is removed from all of them; otherwise all of them get `number` ([`toggle-blocks-as-own-order-list!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L96-L104)). With no children it does nothing.

## Goals / Non-Goals

**Goals:**

- `/num` in Neovim on a block with nested blocks numbers them, or stops numbering them, in one step, as Logseq does, with no change to codekiln's configuration.

**Non-Goals:**

- Numbering grandchildren. Logseq changes only the children one level down.
- Showing numbers in Neovim.

## Decisions

### A candidate carries a list of block edits

`Candidate::block_edit: Option<Replacement>` becomes `Candidate::block_edits: Vec<Replacement>`, and the server sends one text edit per entry. LSP's `additionalTextEdits` is already a list, so no client needs a change. The edits of one candidate do not overlap one another or the typed command. The alternative, a workspace edit sent by a command after the item is accepted, would make the change in two undo steps and need a round trip.

### Plan each child as `Number list` plans one block

The scan that reads a block's property lines for `Number list` moves into `order_list_type`, which returns the property's line, if any, and where a new line goes. `Number list` toggles from that. `Number children` reads it for each child: when any child has the value `number`, each child that has the key loses its line, whatever its value; otherwise each child without `number` gets it. Each child's edit lies after the typed command, because the command is in the parent's own lines, so the edits move by the length of the typed command.

### Offer the command on any block with children

Unlike `Number list`, the command changes no line of the block that holds it, so a block whose first line has no text still gets it. A block without children does not.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and `blink.cmp`, a release build of this branch, on an unsaved page of the encode garden on 2026-12-05:

- After `- steps /num` above `\t- one`, `\t- two` and `\t\t- deep`, the menu listed `Number list` and then `Number children`, both with the detail `logseq.order-list-type:: number`. Accepting `Number children` gave `- steps `, then `\t  logseq.order-list-type:: number` under `\t- one` and under `\t- two`, and left `\t\t- deep` as it was.
- Above `\t- one` with `\t  logseq.order-list-type:: number` and `\t- two`, the menu listed `Number children` first with no detail, and accepting it removed the property line.
- After `- steps /num` followed by `- next`, the menu held no `Number children`.
- No file was written.

On the encode garden, 50 completion requests after `/num` above two children took 0.05 ms at the median and 0.08 ms at the 95th percentile on a three-line page, and 3.00 ms and 3.62 ms at the end of the garden's largest page.

## Risks / Trade-offs

- [A child with an empty first line gets the property on its second line, where Logseq would make it the first line] → The child's first line stays empty either way, and Logseq reads the property in both places.

## Resolved Questions

### 1 - Should a child with another value, such as `bullet`, count as numbered?

No. Logseq's `own-order-number-list?` checks for the value `number` only, so such a child gets `number` when no child is numbered, and loses the line when another child is numbered.

## Open Questions

None.
