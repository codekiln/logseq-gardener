## MODIFIED Requirements

### Requirement: Offer the pages Logseq makes for property keys in completion

Completion after `[[` and `#` SHALL offer each page in the garden index's list of pages for property keys, after page titles, aliases, namespace parents and link-only pages, as an item of kind File with the `detail` `property, no file yet`.

#### Scenario: Link a property key's page
- **WHEN** a block writes `rating:: 5`, no file is named `rating`, and the user types `[[rat`
- **THEN** completion offers `rating` with the `detail` `property, no file yet`

#### Scenario: Property pages off
- **WHEN** `logseq/config.edn` sets `:property-pages/enabled? false`
- **THEN** completion offers no page for a property key

### Requirement: Offer Logseq's built-in pages in completion

Completion after `[[` and `#` SHALL offer each page Logseq 0.10.15 creates in every graph (the task markers, the priorities `A`, `B` and `C`, `Favorites`, `Contents` and `card`) in Logseq's spelling, as an item of kind File with the `detail` `built-in page`. A page file with the same name SHALL take its place.

#### Scenario: A task marker nothing links to
- **WHEN** no file or link names `WAITING` and the user types `[[wait`
- **THEN** completion offers `WAIT` and `WAITING` with the `detail` `built-in page`

#### Scenario: A page file with a built-in name
- **WHEN** the garden has `pages/todo.md` and the user types `[[tod`
- **THEN** completion offers that page as a page with a file, once
