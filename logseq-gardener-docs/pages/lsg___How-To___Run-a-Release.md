tags:: [[Diataxis/How-To]]
see-also:: [[lsg/Releases]], [[lsg/Ref/Release-Archives]]

- # How To Run a Release of the [[lsg/CLI]]
	- ## Overview
		- Releases run by themselves after a pull request merges. Follow these steps to take a change from its pull request to published binaries, to start release preparation without waiting for a merge, and to recover when a step fails. [[lsg/Releases]] explains the flow and the version policy.
	- ## Prerequisites
		- Release automation set up as [[lsg/How-To/Set-Up-Release-Automation]] describes, with the repository Actions variable `RELEASE_ENABLED` set to `true`.
		- `gh`, signed in to an account that can run the repository's workflows.
	- ## Main Steps
		- ### 1. Merge a pull request that releases
			- Give the pull request a title that starts a release: `✨ feat: ...`, `🩹 fix: ...`, or any type with `!` before the colon for a breaking change. Check the title with `mise run pr:title '<title>'`.
			- GitHub squash-merges the pull request after the required `title` and `ci` checks pass.
		- ### 2. Let the release pull request merge
			- The merge starts the `Prepare release` workflow. release-plz creates or updates the release pull request, `🔖 release: prepare v<version>`, and the workflow enables squash auto-merge on it.
			- Read the new version and the `CHANGELOG.md` entry in the release pull request. The pull request merges by itself after it passes the same required checks.
			- **If `Prepare release` fails**, correct its configuration or credentials, then rerun the failed `Prepare release` run. release-plz updates the existing release pull request instead of opening another one.
			- **If a required check fails on the release pull request**, the pull request stays open and no tag is created.
			- **If the App can no longer create a token**, replace its key as [[lsg/How-To/Rotate-the-Release-App-Key]] describes.
		- ### 3. Check the published release
			- After the release pull request merges, `Prepare release` runs again and creates the `v<version>` tag. The tag starts the `Release` workflow, which runs the repository checks alongside the builds of every target, then archives the dependency sources and creates the checksums.
			- When every job succeeds, the workflow completes the GitHub Release with the files that [[lsg/Ref/Release-Archives]] lists. List the releases with:
			- ```sh
			  gh release list --repo codekiln/logseq-gardener
			  ```
			- **If a dist build or the `custom-release-checks` job fails**, the `Release` run creates no GitHub Release, and the tag stays in Git history with no release. The Release retry workflow reruns a job that no runner took. When a test or check failed by chance, rerun the failed jobs with `gh run rerun <run-id> --failed`; the GitHub Release is created once they pass. When the failure is a real problem in the tagged commit, fix it on `main` and let the next release carry the fix. Leave the existing version tag where it is.
	- ## Optional Steps
		- ### Start release preparation without waiting for a merge
		  collapsed:: true
			- If you want a release pull request before the next merge, start the workflow yourself.
			- Run:
			- ```sh
			  gh workflow run prepare-release.yml --repo codekiln/logseq-gardener
			  ```
			- The workflow runs only on `main`.
		- ### Repair an older release with no archives
		  collapsed:: true
			- **If an older GitHub Release holds only `dist-manifest.json`**, its pre-publish check failed and the workflow published the release anyway, without archives, as [Issue #2044 · a failed release check still publishes a release with no archives](https://github.com/codekiln/logseq-gardener/issues/2044) describes. Releases tagged after that issue's fix can't end up this way. Read the failed `custom-release-checks` job first:
				- When the check failed by chance and passes on a second try, rerun the run with `gh run rerun <run-id> --failed`. The builds then run, and the `host` job fails because the release already exists. Download the run's archives with `gh run download <run-id> --pattern 'artifacts-*' --dir <folder>` and add them to the release with `gh release upload <tag> <folder>/*/* --clobber`.
				- When the check fails every time, a rerun can't help, because a rerun uses the workflow files at the tag's commit. Fix the cause on `main` and let the next release follow. Add a line to the incomplete release's notes with `gh release edit <tag> --notes-file <file>` that names the next version to install. Leave the tag where it is.
