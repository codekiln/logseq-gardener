## 1. Release workflow

- [x] 1.1 Move `./release-checks` from `plan-jobs` to `local-artifacts-jobs` in `dist-workspace.toml`, with a comment that says why
- [x] 1.2 Declare the `plan` input in `.github/workflows/release-checks.yml`
- [x] 1.3 Regenerate `.github/workflows/release.yml` with `dist generate`, and confirm `host` needs `custom-release-checks` in its `needs` and `if:`
- [x] 1.4 Run `mise run dist:check`

## 2. Documentation

- [x] 2.1 Say in `lsg/How-To/Run-a-Release` what a failed release check leaves behind and how to recover
- [x] 2.2 Add an entry to the docs journal
