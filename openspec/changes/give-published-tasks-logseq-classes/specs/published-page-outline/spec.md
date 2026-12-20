## MODIFIED Requirements

### Requirement: Render task markers

The publisher SHALL render a task block's marker before its text as Logseq does: a disabled unchecked checkbox and the marker word as a label for TODO, DOING, NOW, LATER, WAIT, WAITING and IN-PROGRESS; a disabled checked checkbox and the text struck through for DONE; the text struck through without checkbox or label for CANCELED and CANCELLED. A priority SHALL render with its brackets, `[#A]`, linked to page `A` when that page is published.

The publisher SHALL put a task's checkbox, label, priority and text in one `span` whose class is the marker word as the block writes it, in lower case, as Logseq 0.10.15 classes a task's title ([block.cljs L1965-1967](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1965-L1967)). The built-in stylesheet SHALL strike `.done`, `.canceled` and `.cancelled` through, as Logseq's does ([common.css L216-221](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/common.css#L216-L221)), so a rule for those classes in a stylesheet passed with `--stylesheet` overrides it.

#### Scenario: Mixed tasks
- **WHEN** a page has DOING, TODO and DONE blocks
- **THEN** the DOING and TODO blocks show unchecked disabled checkboxes and their labels, and the DONE block shows a checked disabled checkbox and struck-through text

#### Scenario: Priority
- **WHEN** a block reads `TODO [#A] ship` and page `A` is not published
- **THEN** the block shows `[#A]` as text after the TODO label

#### Scenario: Logseq's task classes
- **WHEN** a page has blocks marked TODO, DONE, CANCELED and CANCELLED
- **THEN** each block's first line is in a `span` with the class `todo`, `done`, `canceled` or `cancelled`

#### Scenario: A Logseq rule removes the line
- **WHEN** the site is published with `--stylesheet` naming a file that holds `.done, .canceled, .cancelled { text-decoration: none; }`
- **THEN** in a browser, DONE, CANCELED and CANCELLED blocks show no line through, and without the stylesheet they show one
