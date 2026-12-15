## ADDED Requirements

### Requirement: Follow the Hierarchy rows setting in a hover

The Hierarchy list at the end of a page's hover SHALL follow the garden's `:lsg/hierarchy-rows` setting, as the published Hierarchy section does. With `:logseq`, the default, the list SHALL hold every page under the page as a nested list. With `:with-files`, the list SHALL hold only the pages under it that have a file, each by its full name after the page's own.

#### Scenario: Default hover lists every level
- **WHEN** a garden without `:lsg/hierarchy-rows` has files for `Show/Episode/Asset/Audio/Full/mp3` and `Show/Episode/Asset/Audio/Trimmed/mp3`, and the cursor is on `[[Show/Episode]]`
- **THEN** the hover's Hierarchy nests `Asset`, `Audio`, `Full`, `mp3`, `Trimmed` and `mp3`

#### Scenario: With files, the hover lists only pages with a file
- **WHEN** the same garden sets `:lsg/hierarchy-rows :with-files`
- **THEN** the hover's Hierarchy lists `Asset/Audio/Full/mp3` and `Asset/Audio/Trimmed/mp3`
