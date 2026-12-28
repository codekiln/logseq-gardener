## Context

Logseq 0.10.15 groups a page's Linked References under the name of each page that links it, and shows a journal by its title in the graph's `:journal/page-title-format` ([`reference.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/reference.cljs#L190-L245)). LazyVim reaches the same places through snacks.nvim pickers: `gr` for references, `<leader>sd` for diagnostics, grep, and the quickfix picker. Each row there starts with the file's path, cut in the middle to fit, so `pages/lsg___Tutorial___Neovim___…___02-Follow-a-Link-and-Come-Back.md` loses the part that tells it from its siblings.

codekiln's dotfiles (`chezmoi/dot_config/nvim/lua/plugins/snacks-full-path.lua`) already show the selected item's full path in the footer of every snacks picker, through the picker's `on_change` option. That setting decides how a path looks everywhere; this change decides only what a garden row shows.

Options weighed:

- **Wrap snacks.nvim's file name format.** Every snacks picker that lists files draws the path with one function, `Snacks.picker.format.filename`. A wrapper that swaps the path for the page name in garden rows reaches `gr`, diagnostics, grep and the quickfix picker with no configuration and leaves the icon, line, column and text that snacks draws around the path. It depends on a function snacks.nvim does not document as an extension point.
- **A references picker of `lsg`'s own under `gr`.** It would use only snacks' documented options, but it would cover references alone, take LazyVim's own key in garden buffers, and leave diagnostics and grep with paths.
- **A `format` option in the user's snacks config.** Documented, but it needs configuration, against the "works on install" default codekiln set for [Issue #1435](https://github.com/codekiln/logseq-gardener/issues/1435).

## Goals / Non-Goals

**Goals:**

- A row that points into a garden starts with the page's name, as Logseq shows it, in every snacks picker that lists files and in the quickfix list, with no configuration.
- The file's path stays one glance away, in the preview's title.
- Rows outside a garden, and pickers in other projects, look as the user's config makes them.

**Non-Goals:**

- Typing a page name to filter the rows. snacks.nvim matches the text the source gives each item, which holds the path, so `Fruit/Apple` does not match `Fruit___Apple.md`. Matching names needs a change to each source's items; [Issue #1437](https://github.com/codekiln/logseq-gardener/issues/1437) asks only for what a row shows.
- Grouping references by page with the block's children, as Logseq's panel does. The audit records that as not planned.

## Decisions

### Wrap snacks.nvim's file name format and its file preview

`lsg` wraps `Snacks.picker.format.filename` and `Snacks.picker.preview.file` once, when `setup` runs with snacks.nvim loaded, or else the first time a garden's client attaches. The format wrapper calls snacks' own function, then replaces only the part snacks marks as the file with the page name, so the icon, the `:line:col` and the user's `formatters.file` settings for other rows stay as snacks makes them. The preview wrapper sets the item's `preview_title` to the path relative to the working folder, which snacks shows as the preview's title.

The wrapper reaches every picker at once, which a picker of `lsg`'s own could not. If a snacks.nvim release renames the function, `lsg` finds no function to wrap and the rows show paths, as they did before; the LazyVim check fails, so the release that breaks it is noticed.

### The page name wins for a garden row; the user's settings decide every other row

For a row in a garden, `lsg` decides the text. The user's `formatters.file` options, such as `truncate` and `filename_first`, keep applying to every other row, and an `on_change` footer like codekiln's keeps working, since `lsg` does not touch it. A user who wants paths in garden rows too turns `picker_names` off.

### The server names each file, and the plugin keeps the names

`lsg.pageTitles` answers with the title of every page and journal file the index holds, by URI. The index already computes each title from `title::`, the file name and the journal formats, so the plugin needs no rules of its own. A snacks format runs for every row on every redraw and cannot wait for a request, so the plugin asks once when a garden's client attaches, again after a save, and again when a row or a newly opened buffer names a Markdown file in the garden that the answer lacks, once for each such file until the next save, and never more often than a short interval allows. A row in a tree, such as LazyVim's explorer, keeps its file's own name. When the client stops, the plugin forgets the garden's titles and its rows show paths again. When an answer arrives, open pickers draw their rows again.

### Shorten a long name from the front

A name too wide for its column drops namespace parts from the front and shows `…/` in their place, keeping the page's own name whole, as the window's top line does with ` / ` ([Issue #1374](https://github.com/codekiln/logseq-gardener/issues/1374)). The end of a name is what tells siblings apart. The quickfix list shows the whole name, since a quickfix line is not cut.

### The quickfix list through `'quickfixtextfunc'`, only when the user has none

`.claude/rules/logseq-to-lazyvim.md` maps Logseq's references panel to a picker or the quickfix list, and `\u` puts unlinked references in the quickfix list. `lsg` sets the global `'quickfixtextfunc'` when the user's config leaves it empty. The function returns an empty string for an entry outside a garden, which tells Neovim to use its own format for that entry. A user with their own function, such as from nvim-bqf, keeps it.

### `<leader>uR` switches the names, R for rows

LazyVim and its extras use `<leader>un` and `<leader>uN` (the sidekick extra), so N for names is taken. R for rows names what changes: the rows of a picker or list. LazyVim's `<leader>ur` redraws the screen; `<leader>uR` is free in LazyVim and every extra.

## Risks / Trade-offs

- [snacks.nvim changes `format.filename` or `preview.file`] → The wrapper falls back to snacks' own output when it finds no function, and `mise run nvim:lazyvim-check` fails.
- [The titles lag behind an edit to `title::` until the save] → The row shows the title from the last save, which is also what the garden's other pages see.
- [A garden with many pages makes a large answer] → The answer is one string per file, sent once per attach and save.

## Open Questions

None.
