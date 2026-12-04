## ADDED Requirements

### Requirement: Read the garden's comma-separated property keys

`GardenSettings` SHALL read the keywords of `:property/separated-by-commas` in `logseq/config.edn`, in lower case, into `comma_separated_properties`, and SHALL use an empty list when the key is missing or its value is not a collection of keywords.

#### Scenario: A set of keywords

- **WHEN** `logseq/config.edn` writes `:property/separated-by-commas #{:Authors :type}`
- **THEN** `comma_separated_properties` holds `authors` and `type`

### Requirement: Page names in the values of the garden's comma-separated keys

The index SHALL read the value of a property whose key, in lower case, is in `comma_separated_properties` as it reads a `tags::` value: each bare name of the plain text, split on ASCII or full-width commas, SHALL be a page occurrence, and a value in double quotes SHALL give none. Completion in such a value SHALL complete one page name of the list, as in `tags::`. The value of a key outside that list and outside `alias`, `aliases` and `tags` SHALL give no bare page name.

#### Scenario: A key the garden lists

- **WHEN** the garden's setting lists `authors` and a block writes `Authors:: Ann Lee, [[Bo Chen]]` and `editor:: Cy Day`
- **THEN** `Ann Lee` is a page occurrence of the property value kind, `[[Bo Chen]]` is a page link, and `Cy Day` is no occurrence

#### Scenario: Completing a name after a comma

- **WHEN** the garden's setting lists `authors` and the typed text is `authors:: Ann Lee, Fru`
- **THEN** the completion completes one page name, with `Fru` as the typed text
