## ADDED Requirements

### Requirement: Offer the pages Logseq makes for property keys in completion

Completion after `[[`, `#` and in a `tags::` value SHALL offer each page in the garden index's list of pages for property keys, after page titles, aliases, namespace parents and link-only pages, as an item of kind File with the `detail` `property, no file yet`.

#### Scenario: Link a property key's page
- **WHEN** a block writes `rating:: 5`, no file is named `rating`, and the user types `[[rat`
- **THEN** completion offers `rating` with the `detail` `property, no file yet`

#### Scenario: Property pages off
- **WHEN** `logseq/config.edn` sets `:property-pages/enabled? false`
- **THEN** completion offers no page for a property key
