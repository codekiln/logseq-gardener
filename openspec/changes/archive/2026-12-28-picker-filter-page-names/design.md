## Context

`lua/lsg/picker.lua` shows a page's title in each garden row by wrapping snacks.nvim's `format.filename`, which every picker that lists files uses. Matching is separate: snacks.nvim's matcher compares what the user types with `item.text`, which each source fills in its own way, such as the path and line for LSP references or `file:line:text` for grep.

## Goals / Non-Goals

**Goals:**

- Typing the page name a row shows keeps the row, in every picker that shows page names, with no configuration.
- Typing the path still works.

**Non-Goals:**

- Matching a page by an alias. A row stands for a file, and Logseq's Linked References filter lists a page by its own name.
- Changing what grep's live search sends to ripgrep. That search reads file contents, not row names.

## Decisions

- **Wrap the matcher's `update`, not each source.** `Matcher:update(picker, item)` runs once for each item when it is scored, in every picker. While it runs, `lsg` appends the title to `item.text`, and puts the source's own text back when it returns. Copying or pasting a row, the sort's text-length tie-break and the quickfix list therefore see only the source's text. The alternative, a `transform` on each source, needs a list of sources and misses pickers that LazyVim or the user adds. Wrapping `Matcher:_match` would also change the stand-in items that snacks.nvim builds from a drawn row to place match highlights.
- **Append the title, not prepend it.** The source's text keeps its place, so matching against it scores as before.
- **Look a title up once per change.** `M.item_title` keeps each item's title on the item. `M.version` counts each answer to `lsg.pageTitles`, each change to `picker_names` and each garden that stops. An item looks its title up again only when the count has moved, so a large files picker pays the lookup once per item, not once per keystroke.
- **Highlights need no work.** snacks.nvim places match highlights by matching the pattern against the drawn row, which already shows the title.

## Risks / Trade-offs

- [snacks.nvim renames `Matcher:update`] → `lsg` checks that the function exists and skips the wrap; rows then match by path, as before.
- [The matcher runs in a fast event, where Neovim lets no LSP request start, and a file the titles miss asks for them again] → `M.title` starts that request with `vim.schedule`, and records the time first, so one pass of the matcher asks once. Trying the change on a copy of logseq-encode-garden found this.
- [Titles arrive after the user has typed] → When titles arrive or `picker_names` changes, `lsg` runs each open picker's match again. snacks.nvim skips rows that missed when the typed text grows, so `lsg` clears the matcher's record of the typed text first. That record, `matcher.pattern`, is internal to snacks.nvim; `lsg` checks it is a string before it touches it.
