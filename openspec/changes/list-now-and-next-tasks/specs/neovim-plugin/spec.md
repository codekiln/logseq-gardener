## ADDED Requirements

### Requirement: List the NOW and NEXT tasks

`:Lsg now` SHALL run `lsg.nowAndNext` and put its items in the quickfix list, titled `NOW and NEXT`, each at its block's first line with the item's text, and open the quickfix window. With no item, it SHALL say `Nothing in progress or to do in the coming days` and leave the quickfix list as it was. The default key `<localleader>jn`, with the which-key description `NOW and NEXT`, SHALL run the subcommand in normal mode, and `keys.now_next = false` SHALL leave it unset. A server without the command SHALL get the plugin's message that `lsg` is too old.

#### Scenario: List the tasks

- **WHEN** a person presses `\jn` in a garden whose journal of today holds `- NOW Draft`
- **THEN** the quickfix window opens with `NOW: NOW Draft`, and `<CR>` on it opens today's journal at the task

#### Scenario: Nothing to list

- **WHEN** a person runs `:Lsg now` in a garden with no task in progress on recent journals and none on the coming week's journals
- **THEN** the plugin says `Nothing in progress or to do in the coming days`
