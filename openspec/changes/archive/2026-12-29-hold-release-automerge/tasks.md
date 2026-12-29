## 1. Workflow

- [x] 1.1 Turn off auto-merge on open `release-plz-` pull requests as the first step of `.github/workflows/prepare-release.yml`
- [x] 1.2 Turn auto-merge on at the end only when main's newest commit equals `GITHUB_SHA`
- [x] 1.3 Lint the workflow with actionlint

## 2. Verify

- [x] 2.1 After merge, check that the next release pull request had auto-merge turned off and on again by its Prepare release runs, and that its release notes hold every bullet
