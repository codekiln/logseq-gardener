## Context

A Logseq namespace is the set of pages whose names start with the same parts, such as `tuicr`, `tuicr/How-To` and `tuicr/How-To/Review`. codekiln wants to search the text of one namespace from LazyVim ([Issue #1434](https://github.com/codekiln/logseq-gardener/issues/1434)).

Logseq 0.10.15 cannot do this. Its search box offers the filters commands, pages, whiteboards, blocks, files, recents and the current page, and none narrows the search to a namespace ([`cmdk.cljs` at 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs)). The feature is a LazyVim addition, and the new [Search page of the Logseq Desktop in Neovim audit](https://codekiln.github.io/logseq-gardener/lsg/Ref/Logseq-Desktop-in-Neovim/Search/) lists it as one.

Today a LazyVim user can run the snacks.nvim grep picker with a glob such as `-- -g pages/tuicr___*`. That needs the reader to know that `/` becomes `___` in file names, and that `:file/name-format` and escaped characters change the mapping. The glob also misses the namespace's own page, `tuicr.md`, and every page whose file name differs from its title through `title::`.

`lsg` already knows which pages sit under a page. `GardenIndex::namespace_tree` lists them, including pages that only links name, and gives the file of each page that has one. The hover's Hierarchy, the code lens and `lsg.namespacePages` all read that list. The snacks.nvim grep picker takes a list of paths in its `dirs` option and passes them to `rg`, which searches a file named on its command line even when the file is ignored.

Options weighed, from the issue:

- **A glob the plugin builds from the page name.** No server change, but it repeats the file-name rules in Lua and still misses `title::` pages.
- **The server answers with the namespace's files, and the plugin hands them to the grep picker.** The Rust index already turns page names into file names, so the plugin repeats none of those rules, and any editor that talks to `lsg lsp` can run the command. Chosen.
- **An action in `\h`'s picker that greps the pages it lists.** Useful, but [PR #1511](https://github.com/codekiln/logseq-gardener/pull/1511) is rewriting `\h` for [Issue #1374](https://github.com/codekiln/logseq-gardener/issues/1374), so it waits for that change.
- **Journal date ranges**, such as one month of journals. codekiln asked for them in the issue as a later step, and [Issue #1517 · Search the text of a range of journals from LazyVim](https://github.com/codekiln/logseq-gardener/issues/1517) tracks them.

## Goals / Non-Goals

**Goals:**

- From any page, one key searches the text of that page and every page under it, with no setup.
- The reader can widen the search to a namespace higher up, or name any namespace, with page-name completion.
- The search reads the file of every page in the namespace, including the namespace's own page and pages whose file name differs from their title.

**Non-Goals:**

- Search the pages that `\h`, the picker of pages under this page, lists. [PR #1511 · plan navigate-page-namespace for the page name and its namespace](https://github.com/codekiln/logseq-gardener/pull/1511) rewrites that picker, and searching from it can come after that pull request merges.
- Search a range of journals, such as one month.

## Decisions

### Add `lsg.namespaceFiles` to the server

The command takes `{ name }` or `{ textDocument }`, with an optional `up`, and answers with `{ name, files }`, where `files` are URIs. It resolves the name to a page, follows an alias to its page, takes that page's title, drops `up` parts from its end, and lists the title's own file followed by the file of each row of `namespace_tree` that has one, each once.

The command reads `namespace_tree`, the full list of pages under a page, whatever the garden sets `:lsg/hierarchy-rows` to. That setting's `:with-files` value only hides pages that have no file, and the search reads only files, so the setting cannot change what the search finds.

Alternative: extend `lsg.namespacePages`, which takes a URI string. Rejected, because a namespace parent with no file has no URI to pass, `lsg.namespacePages` leaves the page itself out of its answer, and the code lens reads that answer, so changing it would change the code lens. [PR #1511 · plan navigate-page-namespace for the page name and its namespace](https://github.com/codekiln/logseq-gardener/pull/1511) adds `lsg.namespace`, which lists one level of pages under a page for `\h`'s picker. A search needs every level, and only the pages that have files, so it gets its own command.

### Search the current page's namespace with `\/`, and any namespace with `:Lsg search`

`<localleader>/` runs the search on the current page. The mnemonic is double: `/` starts a search in Vim, and `/` joins the parts of a namespaced name. Nothing in LazyVim or its extras maps `\/`. LazyVim's own `<leader>/` greps the whole project, so `\/` reads as its narrower neighbour.

A count before the key widens the search by that many levels: `1\/` on `tuicr/How-To/Review` searches `tuicr/How-To`, and `2\/` searches `tuicr`. One key covers the current page and every namespace above it. `:Lsg search <name>` searches any namespace, completing the name as `:Lsg page` does.

Alternative: always search from the top part of the name. Rejected because a large namespace such as `My` would flood the picker when the reader is deep inside it, and the count gives the wider search in one keystroke.

### Show the matches in LazyVim's grep picker, or in the quickfix list without snacks.nvim

The plugin calls `Snacks.picker.grep` with `dirs` set to the namespace's files and a title naming the namespace, so the reader gets the live grep, preview and keys they already use with `<Space>/`. Without snacks.nvim, the plugin asks for the text with `vim.ui.input`, runs `vimgrep` over the files and opens the quickfix list, so the command still works in a plain Neovim.

## Risks / Trade-offs

- [snacks.nvim passes every file to `rg` on its command line, and Windows, which `lsg` releases for, limits a command line to 32,767 characters. The file paths of the `My` namespace in codekiln's public garden add up to more than that.] → On Windows, when the files would not fit, the plugin searches them with `vimgrep` and the quickfix list instead of the picker. Linux and macOS allow command lines far longer than any namespace in codekiln's gardens.
- [The file list is taken when the picker opens, so a page created while it is open is not searched.] → Reopening the picker takes the new list.
- [When a page has an alias with a `/` in it, such as `alias:: Fruit/Apple/Granny Smith` on the page `Granny`, Logseq lists the page under the alias's namespace as well as under its title.] → `namespace_tree` lists it under both, as the hover's Hierarchy does, so `:Lsg search Fruit/Apple` reads `pages/Granny.md`. A test in `tests/lsp_namespace_files.rs` checks this.

## Open Questions

None.
