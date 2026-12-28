## MODIFIED Requirements

### Requirement: Build lsg on macOS and Windows each Monday and on demand

A `Platform builds` workflow SHALL build `lsg` with `cargo build --release --locked` each Monday and when started by hand, on the runners the `Release` workflow uses: `aarch64-apple-darwin` cross-compiled on `macos-15-intel`, and `x86_64-pc-windows-msvc` on `windows-2022`. The workflow SHALL check that the Apple silicon binary is arm64 and signed, and SHALL keep the binary as a workflow artifact.

#### Scenario: Scheduled run

- **WHEN** Monday 06:17 UTC arrives
- **THEN** the workflow builds `lsg` for both targets and fails when either build fails

#### Scenario: Apple silicon binary is the wrong architecture or unsigned

- **WHEN** the cross-compiled Apple silicon binary is not arm64, or `codesign --verify` rejects it
- **THEN** the Apple silicon build fails
