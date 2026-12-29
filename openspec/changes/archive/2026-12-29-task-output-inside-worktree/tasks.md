## 1. Move task output

- [x] 1.1 Point `scripts/parity/common.py` and the parity scripts' docs at `.try/parity/`
- [x] 1.2 Default `docs:site` to `.try/docs-site/`, `clilint:check` to `.try/clilint-report.json` and the Pagefind experiment to `.try/pagefind/`
- [x] 1.3 Keep the LazyVim profile of `nvim:lazyvim-check`, `nvim:try` and `nvim:first-session` in `.try/lazyvim-check/`, and move the CI cache path

## 2. Guard and lesson

- [x] 2.1 Add the link warning and the path check to `mise run try:doctor`, and try it on `target/parity-before.log` and `.try/parity-before.log`
- [x] 2.2 Add the lesson to `.paved/build-and-try/lessons.md` and the guard to `guards.md`, and update the paved README

## 3. Docs

- [x] 3.1 Rename the `target/` output paths in `CONTRIBUTING.md` and the docs pages
- [x] 3.2 Add a docs journal entry
