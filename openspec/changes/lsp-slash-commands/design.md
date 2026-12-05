## Context

`completion_context` in the SDK reads the cursor's line as text and reports what is being typed. Since [PR #917 — complete Logseq's < block commands, such as <query and <src](https://github.com/codekiln/logseq-gardener/pull/917) it reads a `<` that starts a line's text as a block command, and `Candidate::cursor` places the cursor inside an item's text when the client takes snippets. `/` is already a trigger character, for the path after `](../assets/`.

Logseq 0.10.15's [`commands-map`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L218-L310) lists about forty `/` commands. Some write text at the cursor with `:editor/input` and a `:backward-pos` that places the cursor. The rest open a picker, such as `Date picker`, `Template` and `Link`, or change the whole block, such as the headings, task markers, priorities and `Number list`.

## Goals / Non-Goals

**Goals:**

- `/tod` in Neovim offers `Today`, and accepting it writes today's journal link in the garden's title format, with no change to codekiln's configuration.
- The `/` commands that write text write what Logseq writes, with the cursor where Logseq puts it.

**Non-Goals:**

- Commands that open a picker or a form: `Link`, `Image link`, `Template`, `Date picker`, `Deadline`, `Scheduled`, `Zotero`, `Draw`, `Embed Youtube timestamp` and `Upload an asset`.
- Commands that change the whole block: `h1` to `h6`, the task markers, the priorities `A`, `B` and `C`, `Number list` and `Number children`. `lsg.cycleTask` and `lsg.setPriority` already change a block's marker and priority.
- `Calculator` and `Code block`, which write a block of several lines. `<src` already writes a code fence.
- Commands a garden adds with `:commands` in `logseq/config.edn`, and commands of plugins.

## Decisions

### Offer the commands where a `/` starts the line's text or follows white space

Logseq opens the menu after any `/` typed in a block. In Markdown a `/` also appears inside words, paths, addresses and namespaced page names, such as `and/or`, `https://example.com/a` and `[[Fruit/Pear`. The context needs white space or the start of the line before the `/`, and only letters between the `/` and the cursor, so a path or an address never opens the menu. An open `[[`, `((` or `](../assets/` keeps its own completion, because `completion_context` reads those first.

Text may follow the cursor, as in `- see /under| more`: each command writes text inside a line, so it swallows only the rest of the word after the cursor.

### Pass the local time, not only the date

`Current time` needs the hour and minute. `GardenIndex::completions_in` takes a `ClockTime` in place of a `JournalDate`, and reads the date from it for `[[today` and `SCHEDULED: <`. Without a time, as in `GardenIndex::completions`, the commands that write a day or the time are left out, as `[[today` offers no journal without a date. `ClockTime` gains `date`, `hour` and `minute`.

Logseq writes the time with the browser's `toLocaleTimeString` in 24-hour form, two digits each ([`get-current-time`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/date.cljs#L134-L142)). The server writes `HH:MM`, which is that form in English and most other locales.

### Rank both command lists with one function

`ranked` in `block_commands.rs` takes the names and the typed letters and returns the positions of the matches, best first by Logseq's fuzzy score and in Logseq's order among equal scores. The block commands and the `/` commands share it.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and `blink.cmp`, a release build of this branch, on an unsaved page of the encode garden, whose journal titles read like `2026-12-04 Fri`:

- After `- see /tod` the menu listed `Today` from `lsg lsp` first, ahead of `blink.cmp`'s snippets. Accepting it gave `- see [[2026-12-04 Fri]]`.
- After `- word /under`, accepting `Underline` gave `- word <ins></ins>` with the cursor between the tags, in insert mode.
- After `- /query` the menu listed `Query` and `Query function`. Accepting `Query` gave `- {{query }}` with the cursor before the closing braces.
- After `- /curr`, accepting `Current time` gave `- 22:21`, the local time.
- After `- and/or` the menu held only `blink.cmp`'s snippets and buffer words.
- No file was written.

On the encode garden, 50 completion requests after `- /tod`, timed from Neovim, took 0.07 ms at the median and 0.17 ms at the 95th percentile.

## Risks / Trade-offs

- [A `/` typed after a space in prose, as in `a / b`, opens the menu] → The menu closes on the next character that is not a letter, as it does in Logseq.
- [`Page reference` writes `[[]]` with the cursor inside, but Neovim does not open the page menu by itself afterwards] → Typing a letter opens it, since the server offers page names inside `[[`.

## Resolved Questions

### 1 - Should a `/` inside a word open the menu, as in Logseq?

No. In Markdown a `/` inside a word is part of a path, an address or a page name far more often than a command.

### 2 - Should the commands that change the whole block, such as `/TODO` and `/h2`, be offered?

Not in this change. They need an edit beyond the typed text, and `lsg.cycleTask` and `lsg.setPriority` already cover markers and priorities.

## Open Questions

None.
