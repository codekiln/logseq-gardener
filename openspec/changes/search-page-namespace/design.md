## Context

A Logseq namespace is the set of pages whose names start with the same parts, such as `tuicr`, `tuicr/How-To` and `tuicr/How-To/Review`. codekiln wants to search the text of one namespace from LazyVim ([Issue #1434](https://github.com/codekiln/logseq-gardener/issues/1434)).

Logseq 0.10.15 cannot do this. Its search box offers the filters commands, pages, whiteboards, blocks, files, recents and the current page, and none narrows the search to a namespace ([`cmdk.cljs` at 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs)). The feature is a LazyVim addition, and the audit records it as one.

Today a LazyVim user can run the snacks.nvim grep picker with a glob such as `-- -g pages/tuicr___*`. That needs the reader to know that `/` becomes `___` in file names, and that `:file/name-format` and escaped characters change the mapping. The glob also misses the namespace's own page, `tuicr.md`, and every page whose file name differs from its title through `title::`.

`lsg` already knows which pages sit under a page: the hover's Hierarchy, the code lens and `lsg.namespacePages` all read `GardenIndex::namespace_tree`, which also finds pages that only links name, and the file of each page that has one. The snacks.nvim grep picker takes a list of paths in its `dirs` option and passes them to `rg`, which searches a file named on its command line even when the file is ignored.

Options weighed, from the issue:

- **A glob the plugin builds from the page name.** No server change, but it repeats the file-name rules in Lua and still misses `title::` pages.
- **The server answers with the exact files, and the plugin hands them to the grep picker.** One place knows the rules, and every editor can use the command. Chosen.
- **An action in `\h`'s picker that greps the pages it lists.** Useful, but [PR #1511](https://github.com/codekiln/logseq-gardener/pull/1511) is rewriting `\h` for [Issue #1374](https://github.com/codekiln/logseq-gardener/issues/1374), so it waits for that change.
- **Journal date ranges**, such as one month of journals. The issue names them as a later step.

## Goals / Non-Goals

**Goals:**

- From any page, one key searches the text of that page and every page under it, with no setup.
- The reader can widen the search to a namespace higher up, or name any namespace, with page-name completion.
- The files searched are exactly the namespace's pages with files, including the namespace's own page and pages whose file name differs from their title.

**Non-Goals:**

- Grep the pages listed in `\h`'s picker, once PR #1511 lands its new picker.
- Search a range of journals, such as one month.

## Decisions

### Add `lsg.namespaceFiles` to the server

The command takes `{ name }` or `{ textDocument }`, with an optional `up`, and answers with `{ name, files }`, where `files` are URIs. It resolves the name to a page, follows an alias to its page, takes that page's title, drops `up` parts from its end, and lists the title's own file followed by the file of each row of `namespace_tree` that has one, each once.

It reads `namespace_tree` directly, not the `:lsg/hierarchy-rows` view, because `:with-files` only drops rows without files, and the search skips those anyway.

Alternative: extend `lsg.namespacePages`, which takes a URI string. Rejected because a namespace parent with no file has no URI, its answer leaves out the page itself, and the code lens depends on its shape. PR #1511 adds `lsg.namespace`, which answers one level of children for a picker; a search needs every level and only files, so the two commands stay apart and touch different lines.

### `\/` and `:Lsg search`

`<localleader>/` runs the search on the current page. The mnemonic is double: `/` starts a search in Vim, and `/` joins the parts of a namespaced name. Nothing in LazyVim or its extras maps `\/`. LazyVim's own `<leader>/` greps the whole project, so `\/` reads as its narrower neighbour.

A count climbs: `1\/` on `tuicr/How-To/Review` searches `tuicr/How-To`, and `2\/` searches `tuicr`. This keeps one key for the common case and needs no second key for the top of the namespace. `:Lsg search <name>` searches any namespace, completing the name as `:Lsg page` does.

Alternative: always search from the top part of the name. Rejected because a large namespace such as `My` would flood the picker when the reader is deep inside it, and the count gives the wider search in one keystroke.

### The snacks.nvim grep picker, with a quickfix fallback

Following the table in `.claude/rules/logseq-to-lazyvim.md`, a search box becomes a snacks picker. The plugin calls `Snacks.picker.grep` with `dirs` set to the files and a title naming the namespace, so the reader gets LazyVim's usual live grep, preview and keys. Without snacks.nvim, the plugin asks for the text with `vim.ui.input`, runs `vimgrep` over the files and opens the quickfix list, so the command still works in a plain Neovim.

## Risks / Trade-offs

- [A namespace with thousands of files makes a long `rg` command line.] → Linux allows command lines far longer than the largest namespace in the gardens codekiln keeps; if a garden reaches the limit, a later change can pass the namespace's folder with a glob for each file name instead.
- [The file list is taken when the picker opens, so a page created while it is open is not searched.] → Reopening the picker takes the new list.
- [An alias spelled as a namespaced name places a page in two namespaces in Logseq.] → The command follows the page's title, as the code lens does, and the scenario for aliases records that.

## Open Questions

None.
