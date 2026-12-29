## MODIFIED Requirements

### Requirement: List the NOW and NEXT tasks

`:Lsg now` SHALL run `lsg.nowAndNext` and put its items in the quickfix list, titled `Today's queries`, each at its place with the item's text, and an item without a place as a line of text only, then open the quickfix window. With no item, it SHALL say `Today's queries found nothing` and leave the quickfix list as it was. The default key `<localleader>jn`, with the which-key description `Today's queries (NOW, NEXT)`, SHALL run the subcommand in normal mode, and `keys.now_next = false` SHALL leave it unset. With a server that lacks the command, the plugin SHALL say that `lsg` is too old.

#### Scenario: List the tasks

- **WHEN** a person presses `\jn` in a garden whose config holds Logseq's template queries and whose journal of today holds `- NOW Draft`
- **THEN** the quickfix window opens with `🔨 NOW: NOW Draft`, and `<CR>` on it opens today's journal at the task

#### Scenario: Nothing to list

- **WHEN** a person runs `:Lsg now` in a garden whose default queries match nothing
- **THEN** the plugin says `Today's queries found nothing`
