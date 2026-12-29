## Context

The Release workflow runs when a version tag is pushed. dist builds one archive per target on a GitHub-hosted runner, and the release is published only when every build succeeds.

Several times since v0.0.180, a macOS build waited in GitHub's queue and GitHub cancelled it before any runner took it, with "The job was not acquired by Runner of type hosted even after multiple attempts". Such a job ends `cancelled` with no runner name and no steps. The tag then had no release until someone reran the job:

- Apple silicon on `macos-15`: v0.0.180 ([run 51201977641](https://github.com/codekiln/logseq-gardener/actions/runs/51201977641)); v0.0.182 ([run 51602553498](https://github.com/codekiln/logseq-gardener/actions/runs/51602553498)), two attempts cancelled, the third passed a day later; v0.0.183 ([run 51961496346](https://github.com/codekiln/logseq-gardener/actions/runs/51961496346)), three attempts cancelled, the fourth passed; v0.0.187 ([run 52276787914](https://github.com/codekiln/logseq-gardener/actions/runs/52276787914)); v0.0.188 ([run 52290204225](https://github.com/codekiln/logseq-gardener/actions/runs/52290204225)).
- Intel on `macos-15-intel`: v0.0.189 ([run 52303475087](https://github.com/codekiln/logseq-gardener/actions/runs/52303475087)), two attempts cancelled, while the Apple silicon build in the same run passed.

Both images bill the same macOS minutes, so a spending limit does not explain this. [Issue #1562](https://github.com/codekiln/logseq-gardener/issues/1562) has the investigation.

The options weighed:

- **Rerun jobs that no runner took (chosen).** Every manual rerun so far eventually got a runner. A workflow can do the same thing: wait for the Release run, rerun only the jobs that ended with no runner, and repeat. It works for any queue, including one that starves in future.
- **Move every macOS build to one queue.** Fewer queues means fewer chances to starve, but v0.0.189 shows the Intel queue starves too, so this alone still leaves tags without a release.
- **Build each macOS target on whichever runner is free.** dist assigns each target one runner label, so this would need a hand-written build matrix outside dist.
- **Build macOS archives on Linux** with a macOS cross toolchain such as cargo-zigbuild. It needs Apple's SDK on Linux, whose license allows use only on Apple hardware.

## Goals / Non-Goals

**Goals:**

- A version tag's Release run builds every archive and publishes the release without a manual rerun.
- A job that fails on a runner, such as a broken build, still stops the release for a person to look at.
- The Apple silicon binary still runs on Apple silicon Macs.

**Non-Goals:**

- Build one universal macOS archive that holds both architectures. Readers and mise pick an archive by target, so a universal archive would change the archive names that install docs and mise rely on.

## Decisions

### Rerun a tag's starved jobs from a workflow

`Release retry` runs on `workflow_run` when a Release run triggered by a tag push fails. A run a person cancelled ends `cancelled`, not `failure`, so it is left alone. The workflow calls `mise run release:rerun-starved <run> --attempts 4`, which:

1. waits until the run is completed;
2. reads the jobs of its latest attempt and stops with success when every job succeeded or was skipped;
3. stops with a failure when any job failed or was cancelled after a runner took it, so a person sees a real failure;
4. stops with a failure when the run has already had four attempts;
5. otherwise reruns the failed jobs with `gh run rerun --failed`, which also reruns the jobs that depend on them, such as `host`, waits until GitHub records the new attempt, and goes back to step 1.

The task retries a `gh` call that fails a few times before it gives up, because a wait can last hours.

The loop runs inside one job, so it does not depend on whether a rerun started with the workflow's token starts `Release retry` again. If a second copy starts, a concurrency group keyed on the Release run id holds it until the first finishes, and because the limit counts the run's own attempts, the second copy cannot start more than the limit allows.

The classification reads GitHub's list-jobs API body, so `release:rerun-starved-test` checks it against fixtures with no network.

### Build the Apple silicon archive on the Intel Mac runner

`dist-workspace.toml` maps `aarch64-apple-darwin` to `{ runner = "macos-15-intel", host = "x86_64-apple-darwin" }`. dist installs the Rust target and passes `--target aarch64-apple-darwin` to Cargo, and Apple's linker signs the arm64 binary ad hoc, which macOS requires to run it. The generated `release.yml` does not change, because dist reads the runner from its plan.

With reruns in place, this change matters less, but it still helps: the Intel queue has starved in one release and the Apple silicon queue in five, and with both builds on one queue a release waits on one queue instead of two.

### Check the cross-compiled binary each week

The Platform builds workflow cross-compiles Apple silicon on `macos-15-intel`, checks with `lipo` that the binary is arm64 and with `codesign` that it is signed, and uploads the binary as a workflow artifact. Running the binary needs an Apple silicon runner, so the weekly run stops at these checks. Before this change merged, the binary from [Platform builds run 52296541419](https://github.com/codekiln/logseq-gardener/actions/runs/52296541419) on its branch ran on an Apple silicon Mac and printed `lsg 0.0.188`.

## Risks / Trade-offs

- [A queue could starve for longer than four attempts.] → The workflow fails and the tag waits for a manual rerun, as before. v0.0.183 needed four attempts, exactly the limit.
- [GitHub plans to retire its last Intel Mac image, `macos-15-intel`, in fall 2027, per the [macOS 13 retirement notice](https://github.blog/changelog/2025-09-19-github-actions-macos-13-runner-image-is-closing-down/).] → Before then both Mac archives move to an Apple silicon runner, cross-compiling Intel; the reruns cover that queue as well.
- [A dependency with C code could build for the wrong architecture when cross-compiled.] → The weekly `lipo` and `codesign` checks fail on a binary that is not arm64 or not signed, and a branch build ran on an Apple silicon Mac before this change merged.
- [`workflow_run` uses the workflow file on the default branch.] → The first tag after this change merges is the first run it can retry.
