## Context

`mise.toml` already installs the hooks on entering the folder (`[hooks] enter = "lefthook install"`), and lefthook regenerates the gitignored Rulesync output after a checkout or pull. A fresh clone still needs the tools and the Rust dependencies before the checks run.

## Goals / Non-Goals

**Goals:** one safe-to-rerun command, named the same way in every repository codekiln keeps.

**Non-Goals:** installing Playwright's browsers or Logseq's export toolchain, which only the `parity:` tasks use and which install themselves when run.

## Decisions

- **A file task.** `.mise/tasks/setup`, as the project prefers file tasks with `#MISE` headers.
- **`cargo fetch --locked`.** It fills the Cargo cache from `Cargo.lock` without building, so the first `mise run ci` builds offline-safe and fails early on a lockfile mismatch.

## Risks / Trade-offs

- `mise install` can rewrite `mise.lock` on some machines, as the hooks already do. The task does not commit anything.
