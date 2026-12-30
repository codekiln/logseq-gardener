# Guards: what runs on its own and what stops at a person

An agent harness, such as Claude Code, asks a person before a command that reads or writes outside the folders it allows: usually the worktree, plus a scratch folder the harness names. Nobody may be awake to answer, so a command that asks can stall the work for hours. Stay on the paved commands in the [README](README.md), and the question never comes up.

## Runs with no person

- The `mise run` tasks in the README, from the worktree.
- `./target/release/lsg`, run in place.
- Reading and writing files in the worktree, `.try/` included.
- `git`, `gh` and `cargo` through mise, in the worktree.

## Stops at a person

- Writing your own file under `target/`, such as `> target/parity-before.log` or `--output target/parity-export`. `target/` links outside the worktree, so the write asks a person. Write it under `.try/` instead.
- Copying or moving the build out of the worktree, such as `cp target/release/lsg ~/.cache/...`. `target/` links into Mr Boxington's build cache under `~/Library/Caches`, so even the source of the copy lies outside the worktree. Run the build in place instead.
- Writing under `~/.cache`, `~/.local`, `/tmp` or another repository from a command you type. Use `.try/` in the worktree.
- Pointing `XDG_*` at a fresh folder without also pinning `MISE_DATA_DIR`, `MISE_CACHE_DIR`, `MISE_STATE_DIR` and `MISE_CONFIG_DIR`. mise then reads its settings from the new folder, trusts none of your configuration, and every `lsg` it starts fails. `mise run nvim:try` pins them for you.
- Anything that is the person's to decide: credentials, production, an action in their name.

## When you meet a prompt anyway

Don't wait for an answer. Cancel the command if you can, find the way inside the worktree, and add a lesson to [lessons.md](lessons.md) in the pull request you are on. If no way inside the worktree exists, tell your manager what you need and work on something else.
