## 1. Parser

- [x] 1.1 Keep `:date-formatter` aside in `GardenSettings::parse` and use it as the title format after the loop when no `:journal/page-title-format` was read, treating `nil` as missing
- [x] 1.2 Validate `:date-formatter` like the newer key, with a diagnostic naming `:date-formatter`

## 2. Tests

- [x] 2.1 Add parser tests for each new scenario in the `journal-identity` delta: the older key alone, both keys in either order, a `nil` newer key, and an unsupported `:date-formatter`

## 3. Docs

- [x] 3.1 Update the Logseq Desktop in Neovim audit page that covers journal settings, if a row names the title format
- [x] 3.2 Add the journal entry file and the pull request's `## Changelog` section
