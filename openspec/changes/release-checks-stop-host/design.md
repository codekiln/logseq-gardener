## Context

`dist-workspace.toml` runs `.github/workflows/release-checks.yml` as a `plan-jobs` entry. In the `release.yml` that dist 0.32.0 generates, `build-local-artifacts` needs `custom-release-checks`, so a failed check skips every build. The `host` job doesn't need `custom-release-checks`, and its `if:` starts with `always()` and accepts a skipped build. In [run 52779587067](https://github.com/codekiln/logseq-gardener/actions/runs/52779587067) for v0.0.258, the check failed, every build was skipped, and `host` ran `gh release create` with the manifest alone.

`release.yml` is generated, and `mise run dist:check` fails on a hand edit, so the fix has to live in `dist-workspace.toml` or in a file dist doesn't write.

## Goals / Non-Goals

**Goals:**

- A failed release check leaves the version tag with no GitHub Release.
- Every file dist generates stays under `dist generate --check`.

**Non-Goals:**

- Stopping the builds when a check fails. Every build, Linux included, still runs and costs its runner minutes; only the release is stopped.
- Changing v0.0.257 and v0.0.258, which codekiln decides.

## Decisions

### Run the checks as a `local-artifacts-jobs` entry

With `local-artifacts-jobs = ["./release-checks"]`, dist 0.32.0 generates `custom-release-checks` beside `build-local-artifacts`, adds it to the `needs` of `build-global-artifacts`, `custom-vendor-sources` and `host`, and adds `needs.custom-release-checks.result == 'skipped' || needs.custom-release-checks.result == 'success'` to `host`'s `if:`. A failed check therefore skips `host`, the same way a failed build already does: in [run 51215647440](https://github.com/codekiln/logseq-gardener/actions/runs/51215647440) for v0.0.181, one macOS build failed and `build-global-artifacts`, `custom-vendor-sources`, `host` and `announce` were all skipped.

dist passes the plan to a `local-artifacts-jobs` workflow, so `release-checks.yml` declares a `plan` input, as `vendor-sources.yml` and `attach-manifest.yml` do.

Alternatives considered:

- **A `github-build-setup` step on the Linux build**, the issue's first option. It works: dist copies the step, `if:` included, into `build-local-artifacts`. But `jdx/mise-action` would put mise's shims on the Linux build's `PATH`, so the Linux archive, unlike the others, would be built with Cargo through Mr Boxington (`mbx`, the Cargo wrapper that `mise.toml` turns on). The step would also need a deeper clone than dist's checkout gives, and it would add the checks' time to the Linux build.
- **A hand edit allowed with `allow-dirty = ["ci"]`.** `dist generate --check` would stop guarding `release.yml`, and each dist upgrade would need the edit again.
- **A workflow on `release: published` that turns an incomplete release back into a draft.** The incomplete release would be public until that workflow ran.

## Risks / Trade-offs

- [A failed check no longer stops the builds, which now start at once] → A failed release spends the builds' runner minutes, the same minutes a release that passes spends. That costs less than a public release with no archives.
- [`gh run rerun <id> --failed` after a flaky check] → GitHub reruns the failed check and the jobs that need it, so `host` runs once the check passes.
