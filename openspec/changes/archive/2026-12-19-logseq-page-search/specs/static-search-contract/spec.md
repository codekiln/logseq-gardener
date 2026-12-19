## MODIFIED Requirements

### Requirement: Fuzzy page title matching

Page results SHALL be the results of the shared page search, the port of Logseq 0.10.15's `page-search`, over every published page title and every uniquely resolved alias, in the order it returns, as Logseq's [search dialog](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs) shows them. An alias SHALL be a result of its own, for its page and marked with the alias, as the dialog shows an alias page as its own row.

#### Scenario: Typo still finds the page

- **WHEN** a reader searches `tmx` in the search fixture garden
- **THEN** the page results start with `tmux/Config/local`, marked with its alias `tmux.conf.local`, and then `tmux`, which score the same and keep the order of Logseq's index

#### Scenario: Alias result

- **WHEN** a reader searches `tmux.conf.local`
- **THEN** the only page result is `tmux/Config/local`, marked as matched through its alias `tmux.conf.local`

#### Scenario: A title and its alias

- **WHEN** a reader searches `term` and the page `Terminal` has the alias `term`
- **THEN** the page results are `Terminal` marked with its alias `term`, then `Terminal`
