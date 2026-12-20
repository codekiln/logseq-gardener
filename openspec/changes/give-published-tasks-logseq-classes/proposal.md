## Why

A person who keeps a Logseq garden styles it with `logseq/custom.css`, and passes the same file to `lsg publish --stylesheet` so the published site looks the same. Logseq 0.10.15 gives each task's title its marker word in lower case as a class, such as `done` or `cancelled` ([block.cljs L1965-1967](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1965-L1967)), and strikes finished tasks through with a rule on those classes ([common.css L216-221](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/common.css#L216-L221)). The published site used a class of its own, `task-done`, so a rule such as `.done { text-decoration: none; }` changed Logseq and left the site struck through. Only Logseq's own class names let a rule written for Logseq reach the site unchanged ([Issue #1311 · Give published tasks Logseq's done and canceled classes](https://github.com/codekiln/logseq-gardener/issues/1311)).

## What Changes

- A published task's first line sits in a `span` whose class is the marker word in lower case: `todo`, `doing`, `now`, `later`, `wait`, `waiting`, `in-progress`, `done`, `canceled` or `cancelled`, spelled as the block writes it. The span holds the checkbox, the marker label, the priority and the text, as Logseq's title element does.
- The built-in stylesheet strikes `.done`, `.canceled` and `.cancelled` through, in place of `.task-done`, which no page carries any longer.
- `mise run task-classes:browser-test` publishes a page with and without Logseq's rule in `--stylesheet` and checks the line in Chromium. CI runs it beside the offline browser check.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `published-page-outline`: the requirement "Render task markers" adds that the publisher gives each task its marker word in lower case as a class, as Logseq does.

## Impact

- `crates/logseq-gardener-sdk/src/site/render.rs` and `outline.css`, and their tests.
- `scripts/task-classes/browser.py`, `.mise/tasks/task-classes/browser-test` and `.github/workflows/ci.yml`.
- `logseq-gardener-docs`: `lsg/How To/Customize a Published Site`, `lsg/Plugin-System-Analysis` and a journal entry.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
