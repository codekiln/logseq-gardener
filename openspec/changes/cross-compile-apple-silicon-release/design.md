## Context

The Release workflow runs when a version tag is pushed. dist builds one archive per target on a GitHub-hosted runner, and the release is published only when every build succeeds. Until this change, the Apple silicon archive was built on `macos-15`, an Apple silicon runner.

Several times since v0.0.180, the Apple silicon job waited in GitHub's queue and GitHub cancelled it before any runner took it, with "The job was not acquired by Runner of type hosted even after multiple attempts" and a note that "jobs targeting macOS arm64 runners may experience longer queue times". The tag then had no release until someone reran the job:

- v0.0.180, [run 51201977641](https://github.com/codekiln/logseq-gardener/actions/runs/51201977641).
- v0.0.182, [run 51602553498](https://github.com/codekiln/logseq-gardener/actions/runs/51602553498): two attempts cancelled, the third passed a day later.
- v0.0.183, [run 51961496346](https://github.com/codekiln/logseq-gardener/actions/runs/51961496346): three attempts cancelled, the fourth passed.
- v0.0.187, [run 52276787914](https://github.com/codekiln/logseq-gardener/actions/runs/52276787914), and v0.0.188, [run 52290204225](https://github.com/codekiln/logseq-gardener/actions/runs/52290204225).

In each of these runs, the Intel Mac job on `macos-15-intel` got a runner and passed. Both images bill the same macOS minutes, so a spending limit does not explain the difference. [Issue #1562](https://github.com/codekiln/logseq-gardener/issues/1562) has the investigation.

The options weighed:

- **Cross-compile on the Intel Mac runner.** Apple's toolchain on an Intel Mac builds arm64 binaries, Rust supports `aarch64-apple-darwin` as a cross target, and dist 0.32 accepts a custom runner with a `host` different from the target. The release then needs only runners that have taken every job so far.
- **Retry the Apple silicon job automatically**, for example with a workflow that reruns failed jobs of a Release run. Each attempt waits on the same queue, which has failed three times in a row for one tag, and the retry logic lives outside dist's generated workflow.
- **Switch to `macos-latest`.** The label points to the same Apple silicon pool, so it is likely to fail the same way.
- **Build on Linux with a macOS cross toolchain**, such as cargo-zigbuild. It needs Apple's SDK on Linux, whose license allows use only on Apple hardware.

## Goals / Non-Goals

**Goals:**

- A version tag's Release run builds every archive and publishes the release without a manual rerun.
- The Apple silicon archive runs on Apple silicon as before.

**Non-Goals:**

- Build one universal macOS archive that holds both architectures. Readers and mise pick an archive by target, so a universal archive would change the archive names that install docs and mise rely on.

## Decisions

### Build the Apple silicon archive on the Intel Mac runner

`dist-workspace.toml` maps `aarch64-apple-darwin` to `{ runner = "macos-15-intel", host = "x86_64-apple-darwin" }`. dist installs the Rust target and passes `--target aarch64-apple-darwin` to Cargo, and Apple's linker signs the arm64 binary ad hoc, which macOS requires to run it. The generated `release.yml` does not change, because dist reads the runner from its plan.

A retry would still depend on the queue that fails, and `macos-latest` uses the same pool, so neither removes the dependency.

### Check the cross-compiled binary each week

The Platform builds workflow, which builds on the release runners each Monday, cross-compiles Apple silicon on `macos-15-intel`, checks with `lipo` that the binary is arm64 and with `codesign` that it is signed, and uploads the binary as a workflow artifact. Running the binary needs an Apple silicon runner, which is the queue this change avoids, so the weekly run stops at these checks. A person or agent on an Apple silicon Mac can download the artifact and run it. Before this change merged, the binary from [Platform builds run 52296541419](https://github.com/codekiln/logseq-gardener/actions/runs/52296541419) on its branch ran on an Apple silicon Mac and printed `lsg 0.0.188`.

## Risks / Trade-offs

- [GitHub plans to retire its last Intel Mac image, `macos-15-intel`, in fall 2027, per the [macOS 13 retirement notice](https://github.blog/changelog/2025-09-19-github-actions-macos-13-runner-image-is-closing-down/).] → Before then both Mac archives need a new home, such as cross-compiling Intel on Apple silicon. That change is needed for the Intel archive anyway.
- [A dependency with C code could build for the wrong architecture when cross-compiled.] → The weekly `lipo` and `codesign` checks fail on a binary that is not arm64 or not signed, and a branch build ran on an Apple silicon Mac before this change merged.
- [Both Mac builds now share the Intel pool, so an Intel queue problem would stop both.] → The Intel queue has taken every release job so far; if it fails, the same rerun works as before.
