## Why

Agents work on `lsg` overnight with nobody to answer a permission prompt, so any write outside the agent's worktree can stall the work for hours. On 2026-12-28 a worker wrote a parity log beside the build output and waited for hours, because on codekiln's computers the build folder is a link into a shared build cache outside the worktree. The repository's own tasks put their reports, the docs site and the LazyVim profile in that same folder, which showed agents the wrong place for their files. One plain folder inside the worktree, already ignored by Git and already used for garden copies, can hold all of that output. A dedicated new folder was the close alternative; reusing one folder gives agents a single rule to remember. The design's Context has the details.

## What Changes

- Parity tasks write runs to `.try/parity/<UTC time>/` instead of `target/parity/`.
- `mise run docs:site` publishes into `.try/docs-site/` by default instead of `target/docs-site/`.
- `nvim:lazyvim-check`, `nvim:try` and `nvim:first-session` keep the LazyVim profile in `.try/lazyvim-check/`; CI caches that folder.
- `mise run clilint:check` writes its report to `.try/clilint-report.json`, and the Pagefind experiment defaults to `.try/pagefind/`.
- `mise run try:doctor` warns about top-level links that leave the worktree and checks the paths it is given.
- `.paved/build-and-try/` records the lesson and the guard; the docs pages that named `target/` paths name `.try/`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `project-workflow`: tasks write their own output in `.try/`; `nvim:try` keeps the LazyVim profile there; `try:doctor` checks paths.
- `parity-comparison-harness`: parity runs go to `.try/parity/`.
- `docs-site`: the default output folder is `.try/docs-site/`.

## Impact

`.mise/tasks/` (parity, docs, nvim, clilint, try), `scripts/parity/`, `experiments/pagefind/`, `.github/workflows/ci.yml` and `book-rehearsal.yml` cache paths, `.gitignore`, `.paved/build-and-try/`, `CONTRIBUTING.md` and the docs pages that name these folders. Cargo's output and `lsg` itself are unchanged.

## Citations

- [My/AI/Rule/Fix-the-Class-Not-the-Instance](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Fix-the-Class-Not-the-Instance.md)
- [My/Principle/Own-the-System-Around-the-Models](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Own-the-System-Around-the-Models.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
