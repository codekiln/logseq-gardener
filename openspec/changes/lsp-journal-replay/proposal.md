## Why

`lsg lsp` is judged on an eight-file fixture garden where almost every page has a file. On codekiln's first real journaling session in Neovim, `[[` completion left out a page the journal already linked ([Issue #1003](https://github.com/codekiln/logseq-gardener/issues/1003)), after days of parity work that never saw it. A real garden holds the cases a fixture leaves out, and its journals record what a person actually writes. Every name a journal writes exists in Logseq, so the server can be checked against those names without a copy of Logseq. A comparison with Logseq's own page list would be stronger but needs Logseq's export, which is older than the garden. [Issue #1004](https://github.com/codekiln/logseq-gardener/issues/1004) ranks this check first for its cost, and the design's Context gives the options.

## What Changes

- `mise run lsp:replay <garden>` builds the release binary and runs `scripts/lsp/replay.py`. The script takes every page link, tag, `tags::` value and block reference in the garden's latest journals, types the start of each name into an unsaved buffer and asks for completion, then asks for definition and hover where the journal writes it.
- It prints a table of misses by capability and by kind of name (page with a file, alias, journal, namespace parent only, tag only, link only, block) and the worst groups of misses. `--json` and `--markdown` write the results; `--check` exits 1 on any miss.
- `lsg/How To/Measure Performance` gains a step for the replay, and `lsg/Ref/Command Line` names the task.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: a task replays a garden's journals against the server and reports what it misses.

## Impact

- New `scripts/lsp/replay.py`, which imports `Server` from `scripts/lsp/perf.py`, and `.mise/tasks/lsp/replay`.
- Running the replay in CI is [Issue #1007](https://github.com/codekiln/logseq-gardener/issues/1007), a change of its own.
- Docs pages and the docs journal. No Rust code changes.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
