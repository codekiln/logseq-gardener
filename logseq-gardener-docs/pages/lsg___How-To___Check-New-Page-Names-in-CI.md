tags:: [[Diataxis/How-To]]
see-also:: [[lsg/How-To/Publish-a-Garden-to-GitHub-Pages]], [[lsg/How-To/Look-Up-a-Page-File]]

- # How To Check New Page Names in CI with [[GitHub/Actions]]
	- ## Overview
		- Make a pull request fail when it adds a Logseq page whose file name has a space or a `%` escape, such as `pages/Weekly Review.md` or `pages/Q%3A A.md`. A page named with hyphens instead, such as `Weekly-Review.md`, has the same page name, file name and published address.
		- logseq-gardener provides a GitHub Action for this. Your workflow adds it as one step after `actions/checkout`. It needs no token, no secret, no mise and no `lsg`: it runs a short Python script with the runner's Python 3 and Git.
		- The check judges only the pages a pull request adds. A page that is already in the garden passes, and so does an edit or a rename of one, so a garden with older names can start using the check today.
		- The same check can run on your computer before each commit. See Run the same check before each commit under Optional Steps.
	- ## Prerequisites
		- A Logseq garden in a GitHub repository. The garden can be the whole repository or a folder in it: the check looks in every `pages` and `journals` folder that sits beside a `logseq/config.edn`.
		- A GitHub Actions workflow that runs on pull requests, or a new one, on a Linux or macOS runner. The action runs `python3`, which Windows runners don't have.
	- ## Main Steps
		- ### 1. Add the step to a job
			- In a job that runs on `pull_request`, add the action after `actions/checkout`. Pin it to a release tag, as you would any other action:
			- ```yaml
			  name: Pages
			  on:
			    pull_request:
			    push:
			      branches: [main]
			  jobs:
			    pages:
			      runs-on: ubuntu-latest
			      steps:
			        - uses: actions/checkout@v4
			        - uses: codekiln/logseq-gardener/.github/actions/check-page-names@v0.0.241
			  ```
			- `v0.0.241` is the first release with the action. A newer tag from the [releases page](https://github.com/codekiln/logseq-gardener/releases) works the same way. If the job already runs other checks, add only the `uses:` line under its `steps:`.
			- The action compares with the pull request's base commit. On a push to `main` it compares with the commit before the push. It fetches the Git history it needs, so the default checkout works. To skip that fetch, check out with `fetch-depth: 0`.
			- If the step fails in `git fetch`, check out with `fetch-depth: 0` instead. The action fetches history with the token `actions/checkout` keeps, and a private repository that checks out with `persist-credentials: false` has no token left for it.
		- ### 2. Open a pull request
			- Push the workflow in a pull request. The step passes when the pull request adds no badly named page.
			- When a pull request adds one, the step fails and prints the file with a suggested name:
			- ```text
			  pages/Weekly Review.md: page name has a space or a % escape; try Weekly-Review.md
			  ```
			- Rename the file to the suggestion, change the links to the page, and push again.
			- If the step prints "No base commit to compare with", the run has no base commit, such as the first push of a new branch, so nothing was checked. Pass `base:` with a commit or a ref such as `origin/main` to check it anyway.
	- ## Optional Steps
		- ### Run the same check before each commit
			- Clone logseq-gardener, then run its script in the garden's repository. With no arguments it checks the files you staged:
			- ```sh
			  python3 PATH/TO/logseq-gardener/.mise/tasks/logseq/check-page-names
			  ```
			- Put that command in your pre-commit hook. In a clone of logseq-gardener itself, `mise run logseq:check-page-names` runs the same script.
		- ### Find the badly named pages already in the garden
			- If you want to find the badly named pages that are already in the garden, run `python3 PATH/TO/logseq-gardener/.mise/tasks/logseq/check-page-names --report` in the garden. It lists them by namespace and exits 0.
		- ### Change what the action compares or where it looks
		  collapsed:: true
			- If the job checks out the garden into a folder, or you want to compare with a different commit, set the action's inputs:
			- | Input | Default | What it does |
			  | --- | --- | --- |
			  | `base` | The pull request's base commit, a merge group's base commit, or the commit before a push | Judges the pages added since the merge base of this commit or ref and `HEAD`. |
			  | `working-directory` | `.` | The Git checkout to check, relative to the workspace. Use it when the job checks out the garden into a folder. |
