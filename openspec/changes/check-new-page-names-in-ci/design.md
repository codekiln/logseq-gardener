## Context

The page-name check is a Python mise task in codekiln's private dotfiles, `logseq:check-page-names`, run by a pre-commit hook in logseq-encode-garden, logseq-garden and logseq-gardener. [dotfiles PR #1210](https://github.com/codekiln/dotfiles/pull/1210) gave it `--base`, so a CI job could run it over a pull request. codekiln chose, on [lefthook/Decision/Run-Page-Names-and-Identity-Guard-in-CI](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/lefthook___Decision___Run-Page-Names-and-Identity-Guard-in-CI.md), to move it here as a reusable GitHub Action. The task holds nothing private: two patterns on a file name.

## Goals / Non-Goals

**Goals:**

- One copy of the rule, in a public repository, that a pre-commit hook and a CI job both run.
- A garden adds the check to an existing CI job as one step, pinned to a release tag.

**Non-Goals:**

- Renaming existing pages. `--report` lists them; renaming them is each garden's own work.
- Changing the dotfiles or any garden. Those follow-ups belong to their own repositories.
- Building the check into `lsg`. A garden would then need to install `lsg` to run it.

## Decisions

**A composite action, not a reusable workflow.** A composite action is a step, so a garden adds it beside its other checks in the job it already has. A reusable workflow would be a job of its own, with its own checkout. The decision page records this choice.

**The action runs the task file with the runner's `python3`.** GitHub's hosted runners have Python 3, and the task uses only the standard library and `git`. Running it through mise would make every caller install mise, and building it into `lsg` would make every caller download a release. Because the action and the task live in the same repository, a caller pinned to a tag gets the task from the same tag.

**The task keeps its dotfiles name, `logseq:check-page-names`.** The dotfiles' global task can then become a wrapper that runs this file under the same name, and a garden's `lefthook.yml` doesn't change. The task file lives at `.mise/tasks/logseq/check-page-names`.

**The action finds the base itself.** A garden usually needs no inputs: the action uses the pull request's base commit, the merge group's base commit, or the push's previous commit. On a push with no previous commit, such as a branch's first push, the action skips with a notice instead of judging the whole history, because `--report` already covers the whole graph.

**The action deepens a shallow checkout.** `actions/checkout` fetches one commit by default, and the merge base is then missing. The action runs `git fetch --unshallow` when the clone is shallow, and fetches the base commit when it is missing. A public repository needs no token for this, and `actions/checkout` leaves its token in place for a private one. A garden can pass `fetch-depth: 0` to skip the extra fetch.

**Tests run the task against throwaway Git repositories.** A Python `unittest` under `scripts/check-page-names/` builds small repositories under `.try/`, as [Repository tasks write their own output inside the checkout](../../specs/project-workflow/spec.md) asks, and checks staged, `--base`, merge and `--report` behavior. The CI job runs the action itself on a fixture garden, so the action's input handling is tested as a caller uses it.

## Risks / Trade-offs

- [A garden pinned to an old tag keeps an old rule] → The How To page tells gardens to pin a tag and update it the way they update other actions. The rule rarely changes.
- [Unshallowing a large garden's history is slow] → The fetch transfers history once per job, and a garden can pass `fetch-depth: 0` instead. Gardens are text and small next to most code repositories.
- [A self-hosted runner without `python3`] → The action fails with a plain "python3: command not found". Hosted runners have it.
