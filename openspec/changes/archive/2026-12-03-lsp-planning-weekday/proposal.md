## Why

Logseq reads the date of a `SCHEDULED:` or `DEADLINE:` line and ignores the weekday written after it. A hand-edited `SCHEDULED: <2026-12-04 Mon>` shows in Logseq's agenda on Friday 2026-12-04 while the text says Monday, and Neovim gives no sign of the difference. [Issue #783 — warn when a planning date's weekday does not match its date](https://github.com/codekiln/logseq-gardener/issues/783) scopes this change.

## What Changes

- The index reports a planning date whose weekday names another day as a warning with the code `wrong-weekday`, on the weekday's text. A weekday that differs only in case names the right day.
- `lsg lsp` publishes the warning as a diagnostic, as it does for the other problems.
- For `textDocument/codeAction` on the weekday, the server offers a preferred quick fix titled `Write the weekday <day>` that replaces the weekday. A time and a repeater after it stay.
- `codeActionProvider.codeActionKinds` adds `quickfix`. An editor that creates no files still gets the quick fix.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: a planning date with another weekday is a problem.
- `language-server`: the quick fix, and the requests that get no action.

## Impact

- `crates/logseq-gardener-sdk/src/index/planning_dates.rs` finds the dates; `problems.rs` reports them.
- `crates/logseq-gardener-lsp/src/features/code_actions.rs` offers the quick fix.
- `tests/lsp_diagnostics.rs` and `tests/lsp_code_actions.rs` check the warning and the fix.
- No new dependencies. codekiln's Neovim needs no change: it shows diagnostics and lists quick fixes in the code action menu.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
