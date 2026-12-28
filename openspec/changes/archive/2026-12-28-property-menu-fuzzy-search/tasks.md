## 1. Ranking

- [x] 1.1 Add a helper in `index/completion.rs` that ranks texts as Logseq's `fuzzy-search` does after `property-search` cleans the query: every text in sorted order for a blank query, otherwise by score high first with ties in sorted order and zeros left out.
- [x] 1.2 Rank key, value and list-value candidates with the helper, keeping the count of uses on each candidate.
- [x] 1.3 Add tests for the scenarios in the delta spec, and update tests that relied on the old groups.

## 2. Documentation

- [x] 2.1 Update the Properties page of the Logseq-Desktop-in-Neovim audit: the row's status and Learn it link, and remove #1260 from Gaps and plans.
- [x] 2.2 Describe the order of the property menus where the user guide covers them.
- [x] 2.3 Add a journal entry for today in `logseq-gardener-docs/journals/`.

## 3. Check

- [x] 3.1 Run the SDK tests, `mise run docs:check` and `openspec validate --strict`.
- [x] 3.2 Try property completion with `mise run nvim:try --garden` on a copy of logseq-encode-garden.
