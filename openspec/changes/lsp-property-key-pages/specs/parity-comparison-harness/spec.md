## ADDED Requirements

### Requirement: Count expected differences apart in the completion page check

`mise run parity:pages` SHALL NOT ask completion for a page of Logseq's export whose name is a block id, which `lsg` leaves out on purpose, or a flashcard property such as `card-repeats`, which the Logseq app makes no page for. The report SHALL list each group with its reason and SHALL NOT count them as misses or let them change the exit status of `--check`.

#### Scenario: A block id written as a page name
- **WHEN** a block writes `[[6571d0b4-1f2a-4c3d-9e8f-0123456789ab]]` and Logseq's export lists that page
- **THEN** the report lists it under expected differences, and the missed count leaves it out

#### Scenario: A flashcard property
- **WHEN** a card block writes `card-repeats:: 1` and Logseq's export lists the page `card-repeats`
- **THEN** the report lists it under expected differences
