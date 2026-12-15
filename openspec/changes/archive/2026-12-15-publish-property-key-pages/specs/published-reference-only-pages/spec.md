## ADDED Requirements

### Requirement: Publish a page for each property key

Each published block SHALL refer to the page of every property key it writes, as Logseq 0.10.15's `extract-properties` does ([`block.cljs` L134-L149, L203-L237](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L134-L149)), unless the key is built in, is in `:property-pages/excludelist`, or `:property-pages/enabled?` is off. A key SHALL take the form Logseq stores. A key page with no file SHALL be a reference-only page, and the block SHALL appear in its Linked References.

#### Scenario: A key with no file
- **WHEN** a published page writes `status:: active` in its properties and `status:: done` on a block
- **THEN** a `status` page lists both in its Linked References

#### Scenario: A key with a file
- **WHEN** `pages/status.md` exists and a published block writes `status:: done`
- **THEN** that block appears in the Linked References of the `status` page, and no reference-only page is made

#### Scenario: The stored form
- **WHEN** a block writes `Due_Date:: soon`
- **THEN** the page is `due-date`

#### Scenario: Built-in and excluded keys
- **WHEN** a block writes `collapsed:: true`, or the garden sets `:property-pages/excludelist [:status]` or `:property-pages/enabled? false`
- **THEN** no page is made for `collapsed`, or for `status` respectively

#### Scenario: Other kinds of page
- **WHEN** a key names a page that is also an alias, a journal, a namespace parent or a page hidden by `public:: false`
- **THEN** the block refers to the page that name resolves to, as any reference does; a hidden page stays unpublished and its name unresolved

### Requirement: List a reference-only page once

A reference-only page that a Hierarchy section lists SHALL be written and listed once, as a reference-only page, and SHALL NOT also be written as a generated namespace page.

#### Scenario: A reference-only page under a namespace
- **WHEN** a published block links `[[Deno/Desktop/Settings/Developer]]`, which has no file
- **THEN** `lsg-site.json` lists that page once, with the kind `reference`, and its page has no Namespace notice
