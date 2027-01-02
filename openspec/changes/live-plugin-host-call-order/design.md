## Context

Decision: list each call on its own line in alphabetical order, in the live host module and in the published host, and keep the order with a test.

Every pull request that added a plugin call to the live view since December 2026, such as [PR #2549](https://github.com/codekiln/logseq-gardener/pull/2549) for `registerCommandShortcut` and [PR #2553](https://github.com/codekiln/logseq-gardener/pull/2553) for `insertBatch`, edited the same lines:

- in `crates/logseq-gardener-lsp/src/features/live/host.mjs`, the header comment's list of calls, the one-line `return { … }`, the comment above `extend` that lists its calls, and the end of `extend`'s properties;
- in `crates/logseq-gardener-sdk/src/site/host.mjs`, the header comment's list of calls and the one-line `...live && { … }` spread.

Git reports a conflict when two branches change the same line or add lines at the same place. A one-line list and a list whose new entries go at its end both make every pair of such pull requests conflict. The epic's build order ([comment on Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306#issuecomment-8304082135)) plans six such calls next, several side by side.

The published host is minified by `references::minify`, which trims lines, drops comment lines and joins lines after `,`, `;`, `{` and `}`, so splitting its list over lines adds no bytes to the built script.

## Goals / Non-Goals

**Goals:**

- Two pull requests that each add a different call merge without touching the same line of either host.
- A worker who adds a call learns where to put it from the file it edits.

**Non-Goals:**

- Moving the live host's calls into one file for each group of calls. It would keep pull requests further apart, at the cost of a large move now; the design says why it waits.

## Decisions

**One name to a line, in alphabetical order.** Two new names land on different lines unless they sort next to each other, and then Git still merges them when an unchanged line lies between. Appending at the end, the current pattern, always conflicts. Grouping by kind, such as editing calls and reading calls, leaves the same end-of-group conflict within a group.

**One file for each group of calls: not now.** `host.mjs` holds the calls' shared state, such as the palette's command list and the settings records, and its calls call one another. Splitting it would move most of its lines and make each open pull request, such as those for [Issue #2545](https://github.com/codekiln/logseq-gardener/issues/2545) and [Issue #2546](https://github.com/codekiln/logseq-gardener/issues/2546), rebase across the move. The alphabetical lists give the same result for the lines that conflict now.

**Headers name no call.** The [Plugin Host API reference](../../../logseq-gardener-docs/pages/lsg___Ref___Plugin-Host-API.md) documents each call, so the headers point to it. The comment above `extend` says what kind of call goes there instead of naming them.

**New calls' tests go in their own file.** `tests/live-host.test.cjs` grows at its end with each call, the same pattern. `mise run test` runs every `tests/*.test.cjs`, so a new file needs no registration. The header says so; existing tests stay where they are.

**A test keeps the order.** `tests/live-host-layout.test.cjs` checks the returned object's keys and `extend`'s keys at run time, and reads the published host's source for the spread's names.

## Risks / Trade-offs

- [A plugin that depends on the order of `Object.keys(host)`] → No known plugin does; Logseq's plugin object is a class whose key order no plugin reads. The test suites pass unchanged.
- [Two calls that sort next to each other still conflict] → Rare, and the rebase is one line.
- [The OpenSpec sync appends each new requirement at the end of the `live-plugin-host` spec] → Only the archive pull requests touch that end, and they follow their implementation pull requests one at a time, so this change leaves it.
