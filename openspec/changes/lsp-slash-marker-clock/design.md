## Context

Since [PR #926 — complete Logseq's / commands that change the block, such as /TODO, /A and /h2](https://github.com/codekiln/logseq-gardener/pull/926), `lsg lsp` answers completion after a `/` with the task markers. The SDK cuts the typed `/…` out of the buffer's text, plans an edit on the block that holds it, and the server sends the edit as `additionalTextEdits`. Since [PR #947 — complete Logseq's /Number children command](https://github.com/codekiln/logseq-gardener/pull/947) a candidate carries several such edits. `lsg.cycleTask` writes and closes `CLOCK:` lines with `logbook_edit` in `index/logbook.rs`.

In Logseq 0.10.15, a marker command changes the block's text, and the block's save passes the old and new markers to `with-marker-time` ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L256-L284)). It clocks in when a block without a marker gets `DOING` or `NOW`, on `TODO` to `DOING` and on `LATER` to `NOW`. It clocks out on `DOING` to `TODO`, `NOW` to `LATER`, and `DOING` or `NOW` to `DONE`. Other changes leave the logbook alone. The garden's `:feature/enable-timetracking?` turns all of it off.

## Goals / Non-Goals

**Goals:**

- A task started with `/doing` in Neovim records its time as one started in Logseq does, and `/done` stops it, with no change to codekiln's configuration.

**Non-Goals:**

- Clocking in on a `DOING` or `NOW` block that has no logbook when it is saved unchanged, which Logseq also does. A `/` command that writes the marker the block has changes nothing here.

## Decisions

### One table of marker changes for `/` commands and `lsg.cycleTask`

`marker_clock(from, to)` in `index/logbook.rs` holds Logseq's table, and both callers read it. Every step `lsg.cycleTask` takes gives the same answer as its own match did, so its behavior stays as it is. Keeping a second table in `slash_commands.rs` would let the two disagree.

### Plan the logbook on the text without the typed command

The logbook edit comes from `logbook_edit` on the same text the marker edit comes from, and is placed back in the buffer by `placed`, as the other block edits are. `TypedBlock` keeps the block's tree so the edit needs no second parse. A new drawer at the start of the next line is written instead at the end of the first line with the line break first, so a command typed at the end of the first line takes the drawer in its own place and the edits never meet at one offset.

### Keep the cursor on the first line

When the drawer takes the command's place, the candidate's cursor is set to where the marker's text ends, before the drawer, so a client that takes snippets leaves the cursor where the person was typing. Without snippets the cursor goes to the end of the inserted text, as it does for `/Scheduled`.

### Name the marker in the item's detail

The server's `detail` shows the first line of the inserted text. When only white space comes before the cursor in that text, it reads the block edits instead, so `/doing` at the end of a line shows `DOING`, not `:LOGBOOK:`. Items whose text has the cursor after other text, such as `/Underline`, show what they did before.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and `blink.cmp`, a release build of this branch, on 2026-12-05:

- In a copy of `tests/fixtures/lsp-garden`, which tracks time, after `- buy pears /doing` above `- next`, the menu listed `DOING` first with the detail `DOING`. Accepting it gave `- DOING buy pears `, then `  :LOGBOOK:`, `  CLOCK: [2026-12-05 Sat 04:24:19]` and `  :END:`, with the cursor at the end of the first line.
- After `- DOING buy pears /done` above a logbook whose line opened at 03:00:00, accepting `DONE` gave `- DONE buy pears ` and closed the line with `--[2026-12-05 Sat 04:24:23] =>  01:24:23`.
- In the encode garden, which sets `:feature/enable-timetracking? false`, the same two cases changed the marker and left the logbook as it was.
- No file was written.

On the encode garden with time tracking turned on in a scratch copy of its settings, 50 completion requests after `/doing` took 0.07 ms at the median and 0.10 ms at the 95th percentile on a one-line page, and 3.05 ms and 3.89 ms at the end of the garden's largest page.

## Risks / Trade-offs

- [A block's logbook that Logseq reads differently, such as one after a nested line of plain text] → `logbook_edit` already writes these for `lsg.cycleTask`, and the `/` commands share its placement.

## Resolved Questions

### 1 - Should `/DOING` on a `WAITING` block start the clock?

No. Logseq's table starts the clock only from no marker, `TODO` or `LATER`, and this change follows it.

## Open Questions

None.
