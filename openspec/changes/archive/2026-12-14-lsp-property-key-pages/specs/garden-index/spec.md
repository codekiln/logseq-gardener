## ADDED Requirements

### Requirement: List the pages Logseq makes for property keys

The garden index SHALL list a page for each property key a property line writes, named in lower case with each `_` written as `-`, as Logseq names it. It SHALL leave out Logseq 0.10.15's built-in property keys, such as `id`, `alias`, `tags`, `title`, `icon` and `collapsed`, the keys `:property-pages/excludelist` names, and keys whose page a file, alias or link already answers to. The list SHALL be empty when `:property-pages/enabled?` is false.

#### Scenario: A property key with no page
- **WHEN** a block writes `Due_Date:: today` and no file, alias or link names `due-date`
- **THEN** the list holds `due-date`

#### Scenario: A built-in or excluded key
- **WHEN** a block writes `icon:: x` and `rating:: 5`, and `logseq/config.edn` sets `:property-pages/excludelist [:rating]`
- **THEN** the list holds neither `icon` nor `rating`
