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

- **Wrap the matcher's `update`, not each source.** `Matcher:update(picker, item)` runs once for each item before it is scored, in every picker. Before it runs, `lsg` appends the title to `item.text`, keeping the source's own text in `item.lsg_text`. The alternative, a `transform` on each source, needs a list of sources and misses pickers that LazyVim or the user adds. Wrapping `Matcher:_match` would also change the stand-in items that snacks.nvim builds from a drawn row to place match highlights.
- **Append the title, not prepend it.** The source's text keeps its place, so grep's `file:line` prefix and the sort's text-length tie-break behave as before for items with no title.
- **Look a title up once per change.** `M.version` counts each answer to `lsg.pageTitles`, each change to `picker_names` and each garden that stops. An item looks its title up again only when the count has moved, so a large files picker pays the lookup once per item, not once per keystroke.
- **Highlights need no work.** snacks.nvim places match highlights by matching the pattern against the drawn row, which already shows the title.

## Risks / Trade-offs

- [`item.text` holds the title, and an action that copies `item.text` copies it too] → Only garden rows with a title change, and the title follows the source's text after a space.
- [snacks.nvim renames `Matcher:update`] → `lsg` checks that the function exists and skips the wrap; rows then match by path, as before.
- [The matcher runs in a fast event, where Neovim lets no LSP request start, and a file the titles miss asks for them again] → `M.title` starts that request with `vim.schedule`. Trying the change on a copy of logseq-encode-garden found this.
- [Titles arrive after the user has typed] → The next keystroke matches by title; rows already drawn get their names as before.
