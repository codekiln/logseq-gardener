## ADDED Requirements

### Requirement: List the NOW and NEXT tasks of a day

The index SHALL list, for a day, the blocks that Logseq 0.10.15 shows in the NOW and NEXT lists below that day's journal, from the `:default-queries` in the `logseq/config.edn` Logseq writes into a new graph ([`config.edn`](https://github.com/logseq/logseq/blob/0.10.15/src/resources/templates/config.edn#L206-L241)):

- NOW SHALL hold each block marked `NOW` or `DOING` on a journal from 14 days before the day through the day itself, sorted by priority: `[#A]`, then `[#B]`, then `[#C]`, then blocks with no priority.
- NEXT SHALL hold each block marked `NOW`, `LATER` or `TODO` on a journal after the day and before the day 7 days after it, the six days that follow the day.

A block counts as on a journal when its file is in `journals/` and its name is a date in the garden's `:journal/file-name-format`. A block's marker SHALL be read as Logseq reads it: the first word of its first line, after a heading's `#` marks. A block whose parent is in the same list SHALL be left out, as Logseq shows it inside its parent ([`tree.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/tree.cljs#L102-L107)). Each listed block SHALL appear once, with its list, its file, the place of its bullet's `-` and its first line's text after the bullet. Blocks SHALL come in path order and then source order, before NOW's sort by priority, which keeps that order among blocks of one priority.

#### Scenario: Tasks in progress over the last two weeks

- **WHEN** the day is 2026-12-28 and `journals/2026_12_28.md` holds `- NOW Draft`, `journals/2026_12_14.md` holds `- DOING [#B] Review`, `journals/2026_12_13.md` holds `- NOW Old`, and `pages/Work.md` holds `- NOW Elsewhere`
- **THEN** NOW holds `DOING [#B] Review` and then `NOW Draft`, and leaves out `NOW Old` and `NOW Elsewhere`

#### Scenario: Tasks to do in the coming week

- **WHEN** the day is 2026-12-28 and `journals/2026_12_29.md` holds `- TODO Buy milk` and `- DONE Paid`, `journals/2027_01_03.md` holds `- LATER Call`, `journals/2027_01_04.md` holds `- TODO Too far`, and `journals/2026_12_28.md` holds `- TODO Today`
- **THEN** NEXT holds `TODO Buy milk` and `LATER Call` only

#### Scenario: A task inside another task

- **WHEN** the day is 2026-12-28 and `journals/2026_12_28.md` holds `- NOW Parent` with the child `- NOW Child`, and `- Notes` with the child `- NOW Under notes`
- **THEN** NOW holds `NOW Parent` and `NOW Under notes`, and leaves out `NOW Child`

#### Scenario: A heading task and a word that is not a marker

- **WHEN** the day is 2026-12-28 and `journals/2026_12_28.md` holds `- ## NOW Plan` and `- NOWHERE to go`
- **THEN** NOW holds `## NOW Plan` and leaves out `NOWHERE to go`
