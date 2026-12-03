## Context

When a block is saved with a new marker, Logseq 0.10.15 runs [`with-marker-time` in `handler/editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L256). For `TODO` to `DOING` and `LATER` to `NOW` it calls [`clock-in` in `util/clock.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/clock.cljs#L68), and for `DOING` or `NOW` to `DONE` it calls [`clock-out`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/clock.cljs#L74). Both run only while [`enable-timetracking?` in `state.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/state.cljs#L599) is on, which it is unless `config.edn` sets `:feature/enable-timetracking? false`.

- `clock-in` writes `CLOCK: [2026-12-03 Thu 15:20:11]` with [`insert-drawer` in `util/drawer.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/drawer.cljs#L30). When the block has a `:LOGBOOK:` drawer, the line goes before its `:END:`. Otherwise a new drawer goes after the block's first line, its `SCHEDULED:` and `DEADLINE:` lines and its properties.
- `clock-out` reads the drawer's last line. When that line is `CLOCK: [<start>]`, it becomes `CLOCK: [<start>]--[<end>] =>  01:25:09`. A start time it cannot read leaves the line as it is.
- The time is the local time, written with the formatter `yyyy-MM-dd E HH:mm:ss` from [`date.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/date.cljs#L83). When `:logbook/settings` sets `:with-second-support? false`, the formatter is `yyyy-MM-dd E HH:mm` and the duration is `HH:MM`.

`lsg.cycleTask` plans the marker of the block at a position, or of each block of a range, in `task_markers.rs`, and today refuses the three steps above while the garden tracks time. codekiln's encode garden sets `:feature/enable-timetracking? false`, so the refusal never showed there. A garden with Logseq's default settings refuses the second `:LsgTask`.

## Goals / Non-Goals

**Goals:**

- In a garden that tracks time, every step of the cycle works and leaves the block as Logseq would.
- One undo takes back the marker and the logbook together.

**Non-Goals:**

- Show the time a task ran, as Logseq's clock summary does after the block. An inlay hint could show it later.
- Write clock lines for a marker typed by hand. Logseq does that on save, and the server edits nothing on save.

## Decisions

### The logbook edit joins the marker edit

Each step's plan holds a list of replacements: the marker in the first line, then the logbook when the step writes one. `lsg.cycleTask` sends all of them in one `workspace/applyEdit`, so Neovim applies them as one change. The replacements never overlap, because the marker sits in the first line and the logbook below it.

### The server's clock gives the time

`clock.rs` in the server already asks the operating system for the local date. It now reads the hour, minute and second as well, and the SDK takes the time as an argument, so its tests use a fixed time.

### Lines are added in place

A new drawer goes after the first line and the property, `SCHEDULED:` and `DEADLINE:` lines that follow it, without moving those lines. Logseq also moves a `SCHEDULED:` line that follows a property above it; that reordering is left out, so an edit adds lines and changes one line at most.

### A start time without seconds still closes

`clock-out` reads the start time with the current setting's formatter only, so a line written before the setting changed stays open in Logseq. The index reads a start time with or without seconds and writes the end and the duration in the current format. A start time later than the end leaves the line open, as Logseq's interval refuses it.

### The range answer drops `clocked`

Every block of a range now gets its step, so `clocked` would always be 0. The answer leaves it out, and the server sends no warning about it.

## What Neovim showed

`mise run lsp:nvim-check` with the documented configuration and a release build of this branch ran `:LsgTask` three times on `- Ideas` in the fixture garden, which tracks time. The line read `- LATER Ideas`, then `- NOW Ideas` above `  :LOGBOOK:`, `  CLOCK: [2026-12-03 Thu 15:23:52]` and `  :END:`, then `- DONE Ideas` with `CLOCK: [2026-12-03 Thu 15:23:52]--[2026-12-03 Thu 15:23:52] =>  00:00:00`. `:14,16LsgTask` on three blocks wrote `NOW` and a logbook on the `LATER` block among them.

In headless Neovim with codekiln's LazyVim configuration and the same build, on a copy of the fixture garden, four runs of `:LsgTask` on `- Pear tart` wrote `- LATER Pear tart`; then `- NOW Pear tart` with a logbook after `type:: recipe` that held `CLOCK: [2026-12-03 Thu 15:30:29]`; then `- DONE Pear tart` with `CLOCK: [2026-12-03 Thu 15:30:29]--[2026-12-03 Thu 15:30:31] =>  00:00:02`; then `- Pear tart` with the logbook left in place, as Logseq leaves it. The dotfiles need no change.

On a garden that links the encode garden's 10,737 pages and journals with time tracking on, 20 requests for the step to `DOING` took 0.07 ms at the median, and 20 for the step to `DONE` 0.05 ms. The 95th percentile was 4.9 ms for the first set, from its first request, and 0.09 ms for the second.

## Risks / Trade-offs

- [The computer's clock and Logseq's clock can disagree, for example across time zones] → Both read the local time of the machine they run on, as Logseq on that machine would.
- [A drawer's last line can be a closed line while an open line sits above it, after a hand edit] → The index closes only the last line, as Logseq does, and leaves the others.

## Resolved Questions

### 1 - Which steps write a clock line?

`TODO` to `DOING` and `LATER` to `NOW` add one, and `DOING` or `NOW` to `DONE` closes one, the steps `with-marker-time` handles that the cycle can reach.

### 2 - Where does a new logbook go?

After the block's first line and the property, `SCHEDULED:` and `DEADLINE:` lines that follow it, indented two spaces past the bullet as the block's other lines are.
