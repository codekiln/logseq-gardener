# Lessons from building and trying lsg

Each entry records what an agent ran into while building or trying `lsg`, newest first. Add yours at the top, in the pull request you are on, with the headings below. `mise run try:doctor` prints the latest entries.

## 2026-12-22 A copy of the build out of the worktree waited five hours for a person

- **Symptom:** The worker on Issue #1352 stopped at a permission prompt overnight, after `cargo build` and `cp target/release/lsg ~/.cache/lsg-1352-test/bin/`.
- **Cause:** It built its own LazyVim profile under `~/.cache` with `XDG_*` pointing there. Mr Boxington had deleted `target/release/lsg`, most likely to free space on a nearly full disk, so `lsg lsp` fell back to mise, which read its settings from the new `XDG_*` folders and trusted nothing. The worker then copied the build somewhere stable, outside the worktree, and the harness asked a person.
- **Paved way:** `mise run nvim:try`, which builds right before the try, keeps the garden copy in `.try/`, and pins mise's folders.
- **Link:** [Issue #1504 · Give workers one paved way to build and try lsg](https://github.com/codekiln/logseq-gardener/issues/1504)
