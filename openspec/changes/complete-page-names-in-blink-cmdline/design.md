## Context

blink.cmp asks lsg for the names that complete `Person/` and then picks the `Person/Tiago` matches out of that list itself, so a name past lsg's first 100 under `Person/` never reaches the menu. [Issue #1217 · LazyVim's :Lsg page menu shows names starting with A when I type Person/Tiago](https://github.com/codekiln/logseq-gardener/issues/1217) has the reproduction. In [blink.cmp v1.10.2, commit 78336bc8](https://github.com/Saghen/blink.cmp/blob/78336bc8/lua/blink/cmp/sources/cmdline/init.lua), the command-line source cuts the current argument at the start of the keyword under the cursor, calls `getcompletion()` with the text before it, and answers with `is_incomplete_forward = false`. blink.cmp then filters and ranks the items with its own fuzzy matcher as the person types, without asking again until a new word starts. `/` and space end a keyword, so for `:Lsg page Person/Tiago` the plugin's completion function receives `Person/`, and for `:Lsg page Tiago` it receives an empty name.

Options compared:

- **Chosen: the plugin answers blink.cmp's completion request on `:Lsg page`.** blink.cmp lets a provider's spec override a source's functions (`sources.providers.<id>.override`). The plugin already ships an optional blink.cmp spec in `lazy.lua`. Overriding `get_completions` of the `cmdline` provider gives the plugin the whole line and cursor, so it can ask for the whole typed name and mark the list incomplete. Other command lines pass through unchanged.
- **Rejected: the server returns every name under the namespace.** The server would drop its 100-name limit for `:Lsg page`, and blink.cmp's matcher would rank the names. blink.cmp would then rank names differently from Logseq's `[[` menu. [PR #1215 · fix(completion): list page names as Logseq's `[[` menu does](https://github.com/codekiln/logseq-gardener/pull/1215), still open, makes lsg's `[[` completion follow that menu's order. An empty name, as in `:Lsg page Tiago`, would also make the server send every page of the graph each time a new word starts.
- **Rejected: `:Lsg page` opens a picker.** A picker searches the whole name, but it changes the command for every editor and setup to fix one completion plugin's menu, and the command line's completion would still be wrong.

## Goals / Non-Goals

**Goals:**

- In LazyVim with no configuration, `:Lsg page` and `\p` list the server's names for the whole typed name, in the server's order.
- The LazyVim check catches a return of the bug and tests the checkout's `lazy.lua`.

**Non-Goals:**

- Page-name completion in Snacks' input prompt. In LazyVim, `:Lsg page` typed with no name opens Snacks' input, and blink.cmp does not complete inside it, so after this change that prompt still lists no page names. [Issue #1220 · Complete page names in the prompt `:Lsg page` opens in LazyVim](https://github.com/codekiln/logseq-gardener/issues/1220) tracks it.

## Decisions

- **Override the `cmdline` provider's `get_completions` in `lazy.lua`.** lazy.nvim applies the override in every setup that installs the plugin with lazy.nvim, as it applies the Path and Snippets settings beside it, so a person changes nothing in their blink.cmp configuration. A separate source would need adding to `cmdline.sources`, which would replace LazyVim's or the person's own list.
- **Give every item the typed name as its `filterText` and the server's rank as its `sortText`.** Every item then ties on blink.cmp's score, so the menu keeps the server's order. [PR #1215 · fix(completion): list page names as Logseq's `[[` menu does](https://github.com/codekiln/logseq-gardener/pull/1215), still open, uses the same method for `[[` completion.
- **Replace the whole typed name.** A page name can hold spaces and `/`, so the item's edit runs from the start of the name to the cursor, and the menu label is the whole name.
- **Ask asynchronously and cancel on the next keystroke.** The plugin sends `lsg.pageNames` with the client's `request` method and returns a function that cancels that request. blink.cmp calls it when the next keystroke starts a new request.
- **Delete lazy.nvim's `pkg-cache.lua` in the LazyVim check.** lazy.nvim stores each plugin's `lazy.lua` there, and CI caches the folder, so a change to `lazy.lua` was invisible to the check. On the first run of this change the check read the old `lazy.lua` and failed with the fix in place.

## Risks / Trade-offs

- [blink.cmp renames the provider, or changes how `override` passes the source] → The LazyVim check follows blink.cmp's latest commit, so it fails on such a change.
- [Where Snacks' input is turned off, `:Lsg page` with no name opens Neovim's own `input()` prompt, and there blink.cmp would again filter lsg's first 100 names itself] → The override answers that prompt too, when `getcmdcompltype()` reports the plugin's `complete_page` as the prompt's completion function.
