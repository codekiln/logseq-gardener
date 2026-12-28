## 1. Rerun starved jobs

- [x] 1.1 Add `release:rerun-starved`, which waits for a Release run, reruns jobs cancelled with no runner, and stops on a job that failed on a runner
- [x] 1.2 Add `release:rerun-starved-test` with list-jobs fixtures, and run it from `mise run ci`
- [x] 1.3 Add the `Release retry` workflow on `workflow_run` for tag-started Release runs
- [x] 1.4 Run `release:rerun-starved --dry-run` against v0.0.189's run and a successful run, and check what it reports, including the attempt limit

## 2. Release build

- [x] 2.1 Map `aarch64-apple-darwin` to `macos-15-intel` with host `x86_64-apple-darwin` in `dist-workspace.toml`, with a comment that gives the reason
- [x] 2.2 Check that `dist plan` puts the Apple silicon build on `macos-15-intel` and that `dist generate --check` passes

## 3. Weekly check

- [x] 3.1 Make Platform builds cross-compile Apple silicon on `macos-15-intel`, check the binary with `lipo` and `codesign`, and upload it
- [x] 3.2 Run Platform builds on the branch, download the Apple silicon binary and run it on an Apple silicon Mac

## 4. Wrap-up

- [x] 4.1 Add a journal entry for the change
- [ ] 4.2 After the next release, confirm its Apple silicon archive was built on `macos-15-intel`, and that the release published, with `Release retry` rerunning any job that no runner took
