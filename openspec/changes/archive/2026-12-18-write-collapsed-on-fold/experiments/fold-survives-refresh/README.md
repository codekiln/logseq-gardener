# Fold survives a folding refresh

Checks the question in [Issue #1166](https://github.com/codekiln/logseq-gardener/issues/1166) under "Check first": when the plugin inserts `collapsed:: true` inside a closed fold, `lsg lsp` answers with new folding ranges. Does the fold stay closed after that answer?

Run from the repository root, after `cargo build --release --bin lsg`:

```sh
openspec/changes/write-collapsed-on-fold/experiments/fold-survives-refresh/run
```

The result is recorded in the change's `design.md`.

## Result on 2026-12-18

Neovim 0.12.6 and `lsg` built from `origin/main` at `560e365`:

```text
before: line 3 closed 3..8
right after the edit: line 3 closed 3..9
folding answers after the edit: 1 (waited: true)
after the answer: line 3 closed 3..9
after removing the line from the open fold: line 3 closed -1
```

The closed fold grows by the inserted line and stays closed after the server's answer. An open fold stays open when the line is removed.
