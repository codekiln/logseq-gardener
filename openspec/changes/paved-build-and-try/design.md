## Context

### The incident

On 2026-12-22 the worker on [Issue #1352 · wrap a selection in a link](https://github.com/codekiln/logseq-gardener/issues/1352) wanted to try its build in LazyVim on a real garden. It ran `cargo build --locked --release --bin lsg`, then `cp target/release/lsg ~/.cache/lsg-1352-test/bin/`. Claude Code asked a person to approve the copy, because the copy read and wrote outside the folders the session allows. codekiln was asleep, and the worker waited from about 01:59 to after 06:20. The manager's log and the worker's transcript record each step.

### Five whys

1. **Why did the worker wait five hours?** It ran a command that the harness lets only a person approve, and no person was awake.
2. **Why did it run that command?** It wanted a copy of its build that would stay put. Its first try had failed: `lsg lsp` exited with "Config files in ~/.config/mise/config.toml are not trusted".
3. **Why did `lsg lsp` fail?** The worker had built its own LazyVim profile under `~/.cache`, with `XDG_*` pointing there. Mr Boxington, the shared build cache that `target/` links into, had meanwhile deleted `target/release/lsg`; the disk was 98% full, and Mr Boxington frees space by deleting builds. With no build on PATH, `lsg` fell back to mise, and mise, reading its settings from the new `XDG_*` folders, trusted no configuration.
4. **Why did the worker build its own profile?** The repository told it what to do, "try it on a real garden", but not how. `nvim:lazyvim-check` and `nvim:first-session` run fixed checks; neither starts LazyVim on a garden of your choosing. `nvim:first-session` already pinned mise's folders, but nothing pointed the worker at that lesson.
5. **Why was there no single way?** Each worker that tried a build wrote its own steps, and the knowledge from each try stayed in that worker's transcript or in a line of one brief. Later briefs carried "run `./target/release/lsg` in place", but the #1352 brief predated it, and a brief reaches only the agent it is written for.

### The general problem

A worker that must build and try its change has no single obvious way, so it invents one. An invented way can hit a guard that only a person can answer, and the guard fires when no person is around. A rule in a brief or a memory reaches one agent on one machine. A task in the repository reaches every agent in every harness.

## Goals / Non-Goals

**Goals:**

- One command builds `lsg` and starts LazyVim on a garden with that build and the worktree's plugin, writing nothing outside the worktree from a command the agent types.
- One command tells a worker its options, the guards and earlier agents' lessons, and flags a state that needs fixing.
- A small, tracked config layer that the general skill in codekiln's dotfiles can read in this or any repository.

**Non-Goals:**

- Try the build in codekiln's everyday LazyVim configuration, which loads the released plugin from `lsg-plugin/current`. That needs a way to point the dotfiles' plugin spec at a worktree, which belongs in the dotfiles.

## Decisions

### Copy the garden into `.try/` in the worktree

`nvim:try` copies the garden into `.try/gardens/<name>`, which `.gitignore` lists. A garden that is a Git repository is cloned with `git clone --shared`, which reads the original's objects in place: the copy of logseq-encode-garden takes about ten seconds and leaves the original untouched. A `git worktree add` of the garden was the other option; it writes into the garden repository's `.git`, outside this worktree, and leaves a worktree to clean up there.

### Reuse the LazyVim profile from `nvim:lazyvim-check`

`nvim:lazyvim-check --profile-only` builds `lsg` and the pinned LazyVim profile in `target/lazyvim-check`, loading the plugin from the worktree, and stops before its checks. `nvim:try` reuses that profile, so a try runs in the same LazyVim the checks run in, and pins mise's folders the way `nvim:first-session` does.

### Build right before every try

Mr Boxington may delete `target/release/lsg` to free disk space. `nvim:try` builds first, which costs well under a second when nothing changed, so a try never finds the build missing.

### Name the layer `.paved/build-and-try/`

The general skill's worker, `paved-build-and-try-skill`, and this worker agreed the shape on 2026-12-22. `.agents/` was the first proposal, but RuleSync generates it here and Git ignores it. `.paved/<topic>/` is tracked, names no harness, and leaves room for other paved paths. Lessons are newest first, as `## YYYY-MM-DD <title>` with Symptom, Cause, Paved way and Link. The skill is `build-and-try-in-worktree` in [dotfiles PR #986](https://github.com/codekiln/dotfiles/pull/986).

### `try:doctor` exits 1 only for what the agent must fix

A missing build, or a build older than the source, exits 1 with the command that fixes it. That `target/` lies outside the worktree, that the disk is nearly full, and that a bare `lsg` runs another binary are printed as notes and warnings, because each is normal here and has a paved answer.

## Risks / Trade-offs

- [A garden copy takes disk space, about 300 MB for logseq-encode-garden] → It goes away with the worktree, and `--fresh` replaces it.
- [The `--shared` clone's `origin` is codekiln's checkout] → `guards.md` and the README say edits in `.try/` are throwaway; nothing pushes from there.
- [A worker that never reads the instructions still invents its own way] → The agent instructions name `nvim:try` and `try:doctor` in the section every harness loads, and the doctor prints the lessons.
