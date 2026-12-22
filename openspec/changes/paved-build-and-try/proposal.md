## Why

Agents build and try `lsg` overnight while codekiln sleeps. Each one invents its own way to try a build in Neovim, and an invented way can stop at a harness guard that only a person can answer: one worker waited five hours for an approval to copy its build out of its worktree. codekiln asked for a paved way to do the right thing, plus a diagnostic and a memory of earlier agents' lessons, rather than a detector of wrong moves. The fix must survive a change of model, harness or machine, so it lives in versioned files every agent reads. The design's Context holds the five-whys analysis.

## What Changes

- Add `mise run nvim:try`: build `lsg`, copy a garden into `.try/` in the worktree, and start LazyVim with the worktree's plugin and build, or run a Lua script against a page headless.
- Add `--profile-only` to `mise run nvim:lazyvim-check`, so `nvim:try` reuses its LazyVim profile.
- Add `mise run try:doctor`: check the build and print the paved commands, the guards and the newest lessons.
- Add `.paved/build-and-try/`: `README.md` (commands), `guards.md` (what stops at a person and why) and `lessons.md` (what earlier agents ran into). The general skill `build-and-try-in-worktree` in codekiln's dotfiles reads this layer in any repository.
- Point the agent instructions, the parity loop's try step and `CONTRIBUTING.md` at the paved path.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `project-workflow`: adds requirements for a paved build-and-try task, its diagnostic and its config layer.

## Impact

`.mise/tasks/nvim/try`, `.mise/tasks/try/doctor`, `.mise/tasks/nvim/lazyvim-check`, `.paved/build-and-try/`, `.gitignore`, `.rulesync/rules/overview.md`, `.rulesync/rules/priorities.md`, `CONTRIBUTING.md`. No change to `lsg` itself.

## Citations

- [My/Principle/Own-the-System-Around-the-Models](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Own-the-System-Around-the-Models.md)
- [My/AI/Rule/Fix-the-Class-Not-the-Instance](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Fix-the-Class-Not-the-Instance.md)
- [My/AI/Rule/Suggest-Fixes-That-Reach-Every-Agent](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Suggest-Fixes-That-Reach-Every-Agent.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
