# Build and try a change to lsg

Use these commands to build `lsg` from your worktree and try it, in a terminal or in LazyVim. Each one keeps the build and the trial inside the worktree, so it runs with no person there to approve it. When you are unsure or blocked, run `mise run try:doctor`: it checks the build and prints these commands, the guards and the latest lessons.

## Commands

| To | Run |
|---|---|
| See your options, the warnings and the latest lessons | `mise run try:doctor` |
| Build `lsg` | `mise run build:release` |
| Run the build | `./target/release/lsg <command>` |
| Try the build and the plugin in LazyVim on a copy of a garden | `mise run nvim:try [page]` |
| Try them on another garden | `mise run nvim:try --garden <path> [page]` |
| Check a behavior headless, with a Lua script | `mise run nvim:try --lua <file> [page]` |
| Start over from an unedited copy | add `--fresh` |
| Run the plugin's checks | `mise run lsp:nvim-check` and `mise run nvim:lazyvim-check` |
| Play the book's first session in a real terminal | `mise run nvim:first-session` |

`mise run nvim:try` builds `lsg`, copies the garden into `.try/gardens/` in the worktree, and starts LazyVim there. LazyVim runs at the commit `nvim:lazyvim-check` pins, loads the plugin from your worktree, and finds your build first on PATH. A garden that is a Git repository is cloned with `--shared`, so the copy is quick and leaves the original untouched.

The garden defaults to the worktree's `logseq-gardener-docs`. Set `LSG_TRY_GARDEN`, or pass `--garden`, to try a garden of your own.

To drive LazyVim with keys, start it in a tmux window of your own session and send keys to that window:

```sh
tmux new-window -d -n lsg-try -c "$PWD" "mise run nvim:try journals/2026_12_22.md"
```

## Where things may go

- The build stays in `target/release/`. Run it there.
- A garden to try goes in `.try/gardens/`, through `mise run nvim:try`.
- Scratch files go in `.try/`, which Git ignores.

[Guards](guards.md) says what stops at a person and why. [Lessons](lessons.md) holds what earlier agents ran into.
