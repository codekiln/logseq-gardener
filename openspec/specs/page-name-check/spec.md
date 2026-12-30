## Purpose

A Logseq page whose file name has a space or a `%` escape gets a page name, a file name and a published address that don't match. `logseq:check-page-names` fails on a new page file named that way and suggests a better name. A person runs it in a pre-commit hook, and a garden runs it in CI through the composite action `.github/actions/check-page-names`, so a page added by a rebase, a `--no-verify` commit or a merge on GitHub is caught too.

## Requirements

### Requirement: Fail on a new page whose file name has a space or a percent escape

`logseq:check-page-names` SHALL fail when a change adds a Markdown file in the `pages/` or `journals/` folder of a garden root, a folder that holds `logseq/config.edn`, and the file name without `.md` contains a space or a `%` followed by two hexadecimal digits. For each such file it SHALL print the file's path and a suggested name with spaces turned into hyphens, escapes decoded, characters Logseq percent-encodes removed and letter case kept. It SHALL pass a file that the change edits or renames, and a file outside a garden's `pages/` or `journals/` folder.

The check judges file names on disk, not which pages Logseq knows, so the page cases in the Logseq parity rule do not apply: only a page with a file has a file name, and an alias, a tag, a property value, a namespace parent or a built-in page that has no file of its own is never added as a file. A journal file is judged like any page file.

#### Scenario: A pull request adds a page with a space in its name

- **WHEN** a change adds `pages/Weekly Review.md` to a garden
- **THEN** the check fails and prints `pages/Weekly Review.md` with the suggestion `Weekly-Review.md`

#### Scenario: A pull request adds a page with a percent escape

- **WHEN** a change adds `pages/Q%3A A.md` to a garden
- **THEN** the check fails and suggests `Q-A.md`

#### Scenario: A namespaced page keeps its case

- **WHEN** a change adds `pages/My___Big Idea.md`
- **THEN** the check suggests `My___Big-Idea.md`

#### Scenario: Well-named and existing pages pass

- **WHEN** a change adds `pages/Weekly-Review.md` and edits an existing `pages/Old Page.md`
- **THEN** the check passes

#### Scenario: A Markdown file outside a garden passes

- **WHEN** a change adds `docs/Read Me.md` in a folder with no `logseq/config.edn` beside its parent
- **THEN** the check passes

### Requirement: Judge only the pages a pull request adds

With `--base <ref>`, `logseq:check-page-names` SHALL judge the files added between the merge base of `<ref>` and `HEAD` and `HEAD`. Without `--base`, it SHALL judge the files staged for the next commit, leaving out in a merge the files the merged branch already has. With `--report`, it SHALL list every tracked page that breaks the rule, grouped by namespace, and exit 0.

#### Scenario: A pull request based on an older main

- **WHEN** `main` added a badly named page after the pull request's branch began, and the check runs with `--base main`
- **THEN** the check passes, because the pull request did not add that page

#### Scenario: A merge of main in a pre-commit hook

- **WHEN** a person merges `main`, which added a badly named page, into their branch and the hook runs the check on the staged files
- **THEN** the check passes

### Requirement: A garden runs the check in CI with one step

The repository SHALL provide a composite GitHub Action at `.github/actions/check-page-names` that runs `logseq:check-page-names --base` in the caller's checkout. The action SHALL need only `actions/checkout` before it: no token, no secret, no mise and no build of `lsg`. It SHALL take a `base` input, defaulting to the pull request's base commit, the merge group's base commit or the commit before a push, and a `working-directory` input, defaulting to the checkout's root. It SHALL fetch the history it needs when the checkout is shallow. When no base commit is known, such as on the first push of a branch, it SHALL skip the check with a notice.

#### Scenario: A garden's pull request adds a badly named page

- **WHEN** a garden's workflow runs `actions/checkout` and then the action on a pull request that adds `pages/Weekly Review.md`
- **THEN** the step fails and its log names the file and the suggested name

#### Scenario: A shallow checkout

- **WHEN** the caller checks out with the default fetch depth of one commit
- **THEN** the action fetches enough history to find the merge base and judges the same files as with a full clone

#### Scenario: This repository tests the action

- **WHEN** CI runs on a pull request to logseq-gardener
- **THEN** a job runs the action on the pull request itself and on a fixture garden that adds a badly named page, and fails unless the first passes and the second fails
