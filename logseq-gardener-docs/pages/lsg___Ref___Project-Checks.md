tags:: [[Diataxis/Reference]]
see-also:: [[lsg/How-To/Contribute-a-Change]], [[lsg/Releases]]

- # Project Checks Reference
	- ## Overview
		- `mise run ci` runs the checks that GitHub Actions runs on every pull request and push to `main`. It runs them in the order below and stops at the first failure. Each check is also a task that runs alone. `mise tasks` lists every task, and `mise run <task> --help` shows a task's arguments.
		- The tasks are executable files in [.mise/tasks](https://github.com/codekiln/logseq-gardener/tree/main/.mise/tasks), and [mise.toml](https://github.com/codekiln/logseq-gardener/blob/main/mise.toml) pins the tools they run.
	- ## Checks in mise run ci
		- | Task | What it checks |
		  | --- | --- |
		  | `mise run format` | Rust formatting, with `cargo fmt --all -- --check`. `mise exec -- cargo fmt` applies the formatting. |
		  | `mise run lint` | Clippy, with warnings denied. |
		  | `mise run tests:fixed-waits` | No test sleeps for a fixed time before a check. Such a test passes on a quiet computer and fails at random on a busy one, such as a CI machine. Wait for what the check needs instead, with a generous time limit. A sleep that ends a polling loop passes. A wait that is truly needed, such as one before a check that nothing happens, carries a comment that starts with `fixed-wait:` and says why. |
		  | `mise run tests:clock-asserts` | No Rust test asserts that work finished within a fixed time, such as `assert!(started.elapsed().as_secs() < 2)`. Such a test fails at random on a busy computer. Assert what the code guarantees instead, such as the error it returns or the steps it counted. A time limit on a wait inside a polling loop passes. A bound that is the behavior under test, such as a timeout that must stop a process long before the process would end, carries a comment that starts with `clock-bound:` and says why the margin holds. |
		  | `mise run tests:mod-keys` | No browser test presses `Control` for a key the page reads as Mod, which is Command on a Mac and Control elsewhere, as in Logseq. Such a test passes in CI, which runs on Linux, and fails on a Mac. Press `ControlOrMeta+…` instead, such as `page.keyboard.press('ControlOrMeta+Shift+P')`: Playwright presses Command on a Mac and Control elsewhere. A key that is Control on every platform, such as `Control+n` in the search list, carries a comment that starts with `control-key:` and says why. |
		  | `mise run test` | The workspace tests of the CLI and the SDK, including an SDK example compiled as a library consumer; the SDK's documentation tests; the tests of the hierarchical-help checker and the parity scripts; and the JavaScript tests in `tests/*.test.cjs`. |
		  | `mise run pr:title-test` | The pull request title check accepts valid Conventional Emoji titles and rejects invalid ones. |
		  | `mise run build:release` | The workspace builds as optimized release binaries. |
		  | `mise run lsp:nvim-check` | The Neovim configuration on [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]] starts `lsg lsp` in headless Neovim, and the client attaches to a page of the fixture garden `tests/fixtures/lsp-garden`. |
		  | `mise run parity:budgets` | The sizes of `lsg` pages on the fixture garden stay within the parity budgets. |
		  | `mise run openspec:validate` | Every OpenSpec change and spec validates strictly. |
		  | `mise run parser:baseline-check` | The mldoc parser comparison baseline. |
		  | `mise run parser:sdk-fixtures-check` | The SDK relationship fixtures match the recorded Logseq OG evidence. |
		  | `mise run openspec:check-skill-versions` | The OpenSpec skills in `.rulesync/skills/` match the version of the managed OpenSpec CLI. |
		  | `mise run rulesync:check` | The generated agent instructions match fresh RuleSync output, and every skill that a file in `.rulesync/` names, such as "the `assess-readme-style` skill", is a project skill or a skill installed on the computer for an agent tool such as Claude Code or Codex. In CI, where no agent tool is installed, the check lists the other names and passes, so run it on your own computer to check them. |
		  | `mise run notices:check` | The dependency source inventory and the combined license file match the locked dependencies. |
		  | `mise run docs:check` | The docs site builds with no `lsg` diagnostics; every documentation URL in `lsg` help names a page on that site, as [[lsg/How-To/Link-CLI-Help-to-a-Docs-Page]] describes; the `sh` code blocks in `README.md` run, and its links to the documentation site name pages; every page carries the kind tag its title names; no page brings back a sentence codekiln rewrote by hand, as [[lsg/Ref/Hand-Edit-Lessons]] lists them; and the remaining Markdown documents have `:hidden` entries and working local links. [[lsg/How-To/Edit-the-Documentation]] describes it. |
		  | `mise run clilint:check` | Command behavior and help navigation against the pinned Clilint standards and the saved help assessment. Every check must pass at its full score. [[lsg/How-To/Review-Help-Examples]] refreshes the assessment. |
		  | `mise run release:check` | The release configuration: the release impact test and the dist configuration check, both described below. |
	- ## Release configuration checks
		- `mise run release:check` runs `mise run release:impact-test` and `mise run dist:check`.
		- The release impact test runs the pinned release-plz binary against temporary Git repositories. It checks feature, fix, breaking and non-release commits for both `0.x` and `1.x` versions, checks that a change to the SDK or to the language server alone raises the shared version, and checks that release preparation works for a package added since the latest release tag.
		- dist generates `.github/workflows/release.yml` from [dist-workspace.toml](https://github.com/codekiln/logseq-gardener/blob/main/dist-workspace.toml). `mise run dist:check` fails when the committed workflow differs from what dist generates, and plans a release. After a change to `dist-workspace.toml` or an upgrade of cargo-dist, `mise run dist:generate` regenerates the workflow, and the workflow changes only that way.
	- ## GitHub Actions
		- | Workflow and job | What it runs |
		  | --- | --- |
		  | CI `title` | `mise run pr:title` on the pull request title. Required. |
		  | CI `ci` | `mise run ci`, with the full git history that `lsg` needs to read page dates. Required. |
		  | CI `changes` | On a pull request, runs `.mise/tasks/pr/needs-benchmarks`, which prints `true` when the benchmark jobs below need to run. It prints `false` for a release-plz pull request, and for a pull request that changes only files no benchmark reads: files under `openspec/`, `logseq-gardener-docs/`, `.rulesync/`, `.claude/`, `.agents/`, `.paved/`, `experiments/` or `licenses/`; the Neovim plugin under `lua/`, `plugin/` and `doc/`, with `lazy.lua` and `build.lua`; its tests and tasks under `tests/nvim/`, `tests/clipboard-stand-in/`, `.mise/tasks/nvim/`, `.mise/tasks/work/` and `.mise/tasks/try/`; the Rust test files directly in `tests/`; root Markdown files, `LICENSE`, `THIRD_PARTY_LICENSES.txt` or `lefthook.yml`. |
		  | CI `build-plugins` | On a pull request for which the CI `changes` job prints `true`: the build plugin benchmark on a pinned commit of the encode garden, against the `[build_plugins]` budgets. |
		  | CI `offline-browser` | On a pull request for which the CI `changes` job prints `true`: `mise run offline:browser-test`, offline reading in Chromium, against the browser rows of the `[offline]` budgets. |
		  | CI `lsp-replay` | On a pull request for which the CI `changes` job prints `true`: `mise run lsp:replay` on the same pinned encode garden commit. The job summary shows what `lsg lsp` misses for the names the latest journals write, and the job uploads the results as JSON. A miss does not fail the job. |
		  | CI `publication-speed` | On a pull request for which the CI `changes` job prints `true`: cold and warm `lsg publish` builds of a generated Gitpa-sized garden and a pinned encode garden commit, against the recorded publication speed rows. |
		  | Release | On a version tag only: `mise run ci`, then every binary archive and the vendor archive, and then the GitHub Release. A pull request runs no Release workflow; the `ci` job checks the dist configuration with `mise run dist:check`. |
		  | Main health | After each CI run on `main`: `mise run main:report-ci`, which opens, comments on or closes the `main-broken` issue. |
		  | Journal fold | Each day and on demand: `mise run docs:journal-fold` on `main`, in a pull request that merges itself when its checks pass. |
		  | Platform builds | Each Monday and on demand: `cargo build --release --locked` on macOS and Windows, the release platforms that CI skips on pull requests. |
		- `main` requires the `title` and `ci` checks on the pull request. The pull request does not need to be up to date with `main`, so it merges as soon as its own checks pass and GitHub reports no conflict. [Issue #1335 · Let ready pull requests merge without falling behind main](https://github.com/codekiln/logseq-gardener/issues/1335) records why.
		- After each CI run on `main`, the Main health workflow opens an issue labelled `main-broken` when CI failed on `main`'s newest commit, and closes the issue when CI passes again. Two pull requests that each passed on their own can break `main` together, and this issue is where a manager finds out.
		- Each pull request logs its work in an entry file of its own under `logseq-gardener-docs/.journal-entries/`, so two pull requests never change the same journal and GitHub reports no conflict between them. `mise run docs:journal-fold` appends each entry to the end of its day's journal, in the order the entries merged. The Docs site workflow runs it before it publishes, and the Journal fold workflow runs it on `main` once a day and opens a pull request with the result, which merges itself when its checks pass. [Issue #2133 · Stop the day's journal from making every open pull request conflict](https://github.com/codekiln/logseq-gardener/issues/2133) records why.
		- When someone pushes again to a pull request, GitHub cancels the CI and Docs site runs for the older push. On a push to `main`, CI runs only its `ci` job, without the benchmarks.
	- ## Tasks outside mise run ci
		- `mise run docs:links` requests every web link in `README.md`, including its links to the documentation site, and needs network access.
		- `mise run plugins:browser-test`, `mise run properties:browser-test`, `mise run readable:browser-test` and `mise run search:browser-test` check the published site in a browser. The properties test needs Google Chrome. `mise run offline:browser-test` also runs in its own CI job.
		- `mise run parser:comparison-check` and `mise run parser:og-check` compare parsers and Logseq relationships, and read pinned source from local ghq checkouts.
