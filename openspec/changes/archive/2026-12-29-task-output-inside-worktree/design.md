## Context

The worker on [Issue #1675 · Completion spells a page's title or alias differently from Logseq](https://github.com/codekiln/logseq-gardener/issues/1675) wrote `target/parity-before.log` and `target/parity-export/` and stopped at a Claude Code permission prompt. Mr Boxington, which `mise.toml` turns on for Rust, makes each worktree's `target/` a link into `~/Library/Caches/mbx/targets/v1/<hash>/`. Cargo writes there without a prompt because the agent does not name the path; a redirect or an `--output` the agent types does name it, and the harness asks a person. Reading a report there with a file tool asks too. Mr Boxington also deletes builds to free disk space, as the 2026-12-22 lesson in `.paved/build-and-try/lessons.md` records, so output kept there can vanish.

Before this change these tasks wrote under `target/`: the parity scripts (`target/parity/`), `docs:site` (`target/docs-site/`), the LazyVim profile of `nvim:lazyvim-check`, `nvim:try` and `nvim:first-session` (`target/lazyvim-check/`), `clilint:check` (`target/clilint-report.json`), the Pagefind experiment (`target/pagefind/`), and `release:vendor` (`target/distrib`).

## Goals / Non-Goals

**Goals:**

- Every repository task writes its own output inside the worktree, in a folder that is never a link.
- An agent can check a path before it writes there.

**Non-Goals:**

- Move Cargo's build output out of Mr Boxington's cache, which would give up the shared build work across worktrees.

## Decisions

**Use `.try/` for all non-Cargo output.** `.try/` already exists, Git ignores it, `nvim:try` creates it as a plain folder, and the paved README already sends scratch files there. A new folder such as `.out/` would give agents two places to choose between. Output gets a subfolder named after the task: `.try/parity/`, `.try/docs-site/`, `.try/lazyvim-check/`.

**Leave `release:vendor` at `target/distrib`.** That is cargo-dist's folder, the vendor workflow uploads from it, and the task already takes an output folder as an argument.

**Leave CI's explicit `target/` paths.** CI checks out the encode garden and writes benchmark reports under `target/` on a runner where `target/` is a plain folder and no person is asked. Only the LazyVim cache path moves, because the task now reads its profile from `.try/lazyvim-check/`.

**Check paths in `try:doctor` instead of a hook.** The doctor already is the place an unsure agent runs, and it works in every harness. It resolves each path through links, including paths that do not exist yet, and exits 1 when one leaves the worktree. It also warns about every top-level link that leaves the worktree, so a new link like `target/` shows up without a code change.

## Risks / Trade-offs

- [The first `nvim:lazyvim-check` in each worktree and in CI reinstalls the LazyVim plugins, because the cache key and path changed] → A one-time cost; CI saves the new path after the first run.
- [Old output under `target/parity/` is no longer listed by `parity:compare` and the other tasks that read the latest run] → Run `parity:build` again, or pass `--run <directory>`.
- [`.try/` grows with parity runs and docs sites, and lives inside the worktree] → It goes when the worktree is removed, the same as `target/` before.
