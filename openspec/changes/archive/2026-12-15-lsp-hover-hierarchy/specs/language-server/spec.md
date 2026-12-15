## ADDED Requirements

### Requirement: Show the pages under a page in its hover

The hover of a page SHALL end with `Hierarchy` and the pages under the page's title, or under the name as written for a page without a file, ignoring letter case, as the `{{namespace …}}` hover lists them: a nested list by the last part of each name, including pages that only links, tags and property values name, and their namespace parents. It SHALL list the first 20 and then say how many more there are. A journal, and a page with no page under it, SHALL show no list.

#### Scenario: A page with a file and pages that only links name
- **WHEN** `pages/Fruit.md` and `pages/Fruit___Apple.md` exist, a journal links `[[Fruit/Quince]]` and `[[Fruit/Pear/Asian]]`, and a client hovers `[[fruit]]`
- **THEN** the hover ends with `Hierarchy`, then `Apple`, `Pear` with `Asian` under it, and `Quince`

#### Scenario: A namespace parent with no file
- **WHEN** a client hovers `[[Fruit/Pear]]` in that garden
- **THEN** the hover says the page has no file and ends with `Hierarchy` and `Asian`

#### Scenario: A long hierarchy
- **WHEN** links name 22 pages under `Many` and a client hovers `[[Many]]`
- **THEN** the hover lists 20 of them and ends with `2 more pages`

#### Scenario: A page with nothing under it
- **WHEN** a client hovers `[[Fruit/Apple]]` in that garden
- **THEN** the hover has no `Hierarchy`
