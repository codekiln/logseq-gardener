## ADDED Requirements

### Requirement: List the tasks scheduled or due in the coming days

`:Lsg scheduled` SHALL run `lsg.scheduledDeadlines` and put its items in the quickfix list, titled `Scheduled and deadline`, each at its block's first line with the item's text, and open the quickfix window. With no item, it SHALL say `Nothing scheduled or due in the coming days` and leave the quickfix list as it was. The default key `<localleader>js`, with the which-key description `Scheduled and deadline`, SHALL run the subcommand in normal mode, and `keys.scheduled = false` SHALL leave it unset. A server without the command SHALL get the plugin's message that `lsg` is too old.

#### Scenario: List the week's tasks

- **WHEN** a person presses `\js` in a garden with a task scheduled tomorrow
- **THEN** the quickfix window opens with the task, and `<CR>` on it opens the task's page at the task

#### Scenario: Nothing to list

- **WHEN** a person runs `:Lsg scheduled` in a garden with no open task dated in the coming days
- **THEN** the plugin says `Nothing scheduled or due in the coming days`
