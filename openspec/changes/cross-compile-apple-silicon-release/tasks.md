## 1. Release build

- [x] 1.1 Map `aarch64-apple-darwin` to `macos-15-intel` with host `x86_64-apple-darwin` in `dist-workspace.toml`, with a comment that gives the reason
- [x] 1.2 Check that `dist plan` puts the Apple silicon build on `macos-15-intel` and that `dist generate --check` passes

## 2. Weekly check

- [x] 2.1 Make Platform builds cross-compile Apple silicon on `macos-15-intel`, check the binary with `lipo` and `codesign`, and upload it
- [x] 2.2 Run Platform builds on the branch, download the Apple silicon binary and run it on an Apple silicon Mac

## 3. Wrap-up

- [x] 3.1 Add a journal entry for the change
- [ ] 3.2 After the next release, confirm its Apple silicon archive was built on `macos-15-intel` and the release published without a rerun
