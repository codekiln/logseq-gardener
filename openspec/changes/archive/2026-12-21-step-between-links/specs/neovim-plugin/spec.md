## ADDED Requirements

### Requirement: Step between the Logseq links in a buffer

In a buffer the `logseq_gardener` client is attached to, the plugin SHALL set `]r` and `[r` in normal and visual mode. `]r` SHALL move to the next Logseq link and `[r` to the previous one, and each SHALL select the whole link in characterwise visual mode, the same text `ar` selects. The plugin SHALL get the links from the server's `lsg.links` command, which SHALL list in document order each page reference, tag, block reference, page that a property value names, and the reference inside `{{embed …}}` and inside the parentheses of `[label](…)`. A nested reference SHALL be listed once, at the outer link. The list SHALL leave out a block's own `id::` value, property keys, planning dates and anything in a code block or inline code.

In visual mode the step SHALL start from the start of the selection, and in normal mode from the cursor. Next SHALL be the first link that starts after that column and previous the last link that starts before it. A count SHALL step that many links. Past the last or first link, the key SHALL wrap around and say so when `'wrapscan'` is set, and otherwise stay where it is and say there is no next or previous link. In a buffer with no link, the key SHALL say that the buffer has no Logseq link and change nothing. Stepping SHALL never change the buffer or open a page.

`setup()` SHALL accept `keys.link_next` and `keys.link_previous`, where `false` leaves the key unset, and each key SHALL have a which-key description.

Logseq has no key for stepping between links, so the keys have no Logseq behavior to match. The keys visit links the server already finds, so they add no page to what lsg knows, offers, shows or publishes.

#### Scenario: Step forward and back with the link selected

- **GIVEN** the line `Eat [[Apple]] with #sweet and ((66f1a2b0-0000-4000-8000-000000000002))` and the cursor on `Eat`
- **WHEN** the user presses `]r`, `]r`, `]r`, then `[r`
- **THEN** the selection is `[[Apple]]`, then `#sweet`, then `((66f1a2b0-0000-4000-8000-000000000002))`, then `#sweet`, and the buffer is unchanged

#### Scenario: A labelled link and an embed are visited at their reference

- **WHEN** the user presses `]r` before `[the pear page]([[Fruit/Pear]])` and then before `{{embed [[Fruit]]}}`
- **THEN** the selection is `[[Fruit/Pear]]`, then `[[Fruit]]`

#### Scenario: A nested link is visited once

- **WHEN** the user presses `]r` before `[[Fruit [[Apple]]]]` and then again
- **THEN** the first selection is `[[Fruit [[Apple]]]]` and the second is the next link after it

#### Scenario: Unicode and concealed links

- **GIVEN** `conceallevel=2` and the line `Café [[Crème brûlée]] [[Ünïcode]]`
- **WHEN** the user presses `]r` twice
- **THEN** the selection is `[[Crème brûlée]]`, then `[[Ünïcode]]`

#### Scenario: Code is not a link

- **GIVEN** a fenced code block holding `[[Not a link]]` and the inline code `` `#nope` ``
- **WHEN** the user presses `]r` from above them
- **THEN** neither is selected

#### Scenario: Wrap at the last link

- **GIVEN** `'wrapscan'` is set and the last link is selected
- **WHEN** the user presses `]r`
- **THEN** the first link in the buffer is selected and lsg says it wrapped to the first link

#### Scenario: No wrap

- **GIVEN** `'nowrapscan'` and the last link is selected
- **WHEN** the user presses `]r`
- **THEN** the selection is unchanged and lsg says there is no next Logseq link

#### Scenario: A buffer with no link

- **WHEN** the user presses `]r` in a page with no link
- **THEN** the mode and cursor are unchanged and lsg says the buffer has no Logseq link

#### Scenario: Keys set to false

- **WHEN** `setup` runs with `keys = { link_next = false, link_previous = false }`
- **THEN** `]r` and `[r` are not mapped in a Logseq buffer, and Neovim's own keys keep working
