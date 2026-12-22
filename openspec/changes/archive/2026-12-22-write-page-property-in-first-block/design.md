## Context

`O` on a page's first line copies the `- ` of the block below, through `comments=b:-` and the `o` flag in `formatoptions`. A page property has no dash, so the person had to press `Ctrl-u` before typing `tags::`. Logseq 0.10.15 treats a first block whose first line holds `:: ` as the page's properties and writes it without its dash ([`file/core.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/file/core.cljs#L34-L46)).

## Goals / Non-Goals

**Goals:**

- `gg`, `O` and `tags:: ` write a page property with no extra key, as typing in Logseq's first block does.

**Non-Goals:**

- Offering property keys in the completion menu on a page's first `- ` line.
- Rewriting a first block that already holds `- key:: value` when the person has not typed on that line.

## Decisions

- **Drop the dash when the person types `key:: `, not when `O` opens the line.** `O` on the first line also starts an ordinary first block, so `O` cannot know which the person wants. The `:: ` after a key says it. The alternative of `O` writing no dash on a page with no properties would make every new first block need a typed `- `.
- **Act only when the line starts with a key.** Logseq checks for `:: ` anywhere in the first line. lsg acts only on `- key:: `, so text such as `- write tags:: here` keeps its dash while the person types. A page Logseq would rewrite in that case is rare, and removing the dash mid-sentence would surprise the person.
- **Keep the server's key completion as it is.** Offering keys on the first `- ` line would open the menu on most first words of a new page, and Enter would then pick a key such as `type:: ` in place of starting a new block. The person types the key, and the value menu opens after `::` as before.
- **Watch `TextChangedI`, and check again on `InsertLeave`.** `TextChangedI` removes the dash as the space is typed. Neovim skips `TextChangedI` while keys wait in the input, as in a macro or `.`, so `InsertLeave` checks the lines the insert changed (`'[` to `']`).

## Risks / Trade-offs

- [The edit runs inside an autocommand during Insert mode] → It joins the insert's undo step, so one `u` undoes the property and the dash, which the test checks.
