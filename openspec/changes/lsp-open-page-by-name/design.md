## Context

Logseq Desktop makes a page in one step: type its name in search and choose Create ([`cmdk.cljs` in Logseq 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs#L500-L515)). Logseq writes no file for the new page until it holds text.

`lsg lsp` can already find a page's file from its name, rank page names, and show a file in the editor. `GardenIndex::destinations` finds the file for a page name: the page's own file, the file of the page that declares the name as an alias, or, for a new name, the file Logseq would create under `:file/name-format`. Completion after `[[` ranks page titles, aliases, namespace parents and journal titles, and after `[[Fruit/` it puts the pages one level beneath `Fruit` first. `lsg.openJournal` shows a journal's file, or the file Logseq would create, with `window/showDocument`, and writes nothing.

Today a person can reach that code only by writing a link. codekiln names their daily log pages by date under a namespace, such as `LazyVim/Log/26/12/06-Sun`, so the page codekiln makes next is usually a sibling of the current one.

Some gardens sit in a folder of a repository, such as `logseq-gardener-docs/` in this one. The documented Neovim configuration passes the folder that holds `logseq/config.edn` to the server as its root, so the server reads such a garden like any other.

[PR #960 · warn about page names that are not URL-safe](https://github.com/codekiln/logseq-gardener/pull/960) holds the code for [Issue #957 · Warn about page names that aren't valid URL paths](https://github.com/codekiln/logseq-gardener/issues/957): a garden setting, `:lsg/url-safe-page-names`, and a function that suggests a URL-safe name. PR #960 is still open, so neither is on `main` yet.

## Goals / Non-Goals

**Goals:**

- A person in Neovim presses one key, types a page name with completion, and lands on the page: its file, the file of the page an alias names, or a new buffer at the file Logseq would create, holding one empty bullet, with nothing on disk until they save.
- Starting a sibling of the current page takes one key, with the current namespace already typed.

**Non-Goals:**

- Shipping the keys in a Neovim plugin. [Issue #841 · Ship lsg's Neovim setup with LazyVim defaults](https://github.com/codekiln/logseq-gardener/issues/841) decides the form and the final key map; this change documents Lua and suggested keys that #841 can take over.
- Warning about a new page's name in a garden that sets `:lsg/url-safe-page-names`, and offering the suggested name. codekiln asked for this warning in [Issue #959 · Create or open a page by its Logseq name from Neovim](https://github.com/codekiln/logseq-gardener/issues/959), but the warning needs the URL-safe check from [PR #960 · warn about page names that are not URL-safe](https://github.com/codekiln/logseq-gardener/pull/960), which is not on `main` yet. [Issue #962 · Offer the URL-safe name when :LsgPage creates a page](https://github.com/codekiln/logseq-gardener/issues/962) tracks the warning.

## Decisions

### The server shows the page and writes no file

`lsg.openPage` takes a page name, finds its file with `destinations`, sends `window/showDocument`, and answers with `uri`, `title` and `exists`, the same shape as `lsg.openJournal`. When the name matches several files, it opens the one that sorts first by path, as `lsg.openJournal` does. For a page with a file, `title` is the page's title, so the name `Malus`, an alias of `Fruit/Apple`, gets the title `Fruit/Apple`. For a new page, `title` is the typed name with the spaces at its ends trimmed. An empty name is an error.

The server writes nothing. The server could have created the file with a workspace edit, as the code action `Create the page` does. Neovim writes an empty file to disk when it applies that edit, and [Issue #959 · Create or open a page by its Logseq name from Neovim](https://github.com/codekiln/logseq-gardener/issues/959) asks for no file until the person saves.

### The editor writes the empty bullet

The documented Neovim command puts `-` in the buffer of a new page after the server answers, when the buffer is empty, leaving it modified and unsaved. Logseq saves an empty block as `-`, and the `Create the page` code action writes the same. Doing this in the editor keeps the server free of edits to files that do not exist, which other editors handle differently.

### Neovim's command line completes names from the server

`lsg.pageNames` takes the typed text and answers with the names that completion after `[[` would offer for it, as plain strings, at most 100 of them, the same limit `[[` completion uses. `lsg.pageNames` and `[[` completion call the same ranking code, so both list names in the same order.

`:LsgPage` is a user command with one argument and a completion function that calls `lsg.pageNames`. Neovim's command line already completes as the person types with `blink.cmp` in LazyVim, and with `Tab` without it, so the command needs no prompt window of its own. Neovim splits the argument at spaces for completion, but passes the whole argument, spaces included, to the command. The completion function therefore sends the whole argument to the server and returns each name without the part before the last word, keeping only names that start with that part.

`workspace/symbol` was the alternative source. It finds pages by a fuzzy name but leaves out namespace parents and journal dates, and ranks without the namespace levels that make `Fruit/` useful.

### The server tells Neovim the current page's namespace

`lsg.pageNames` also takes an optional document URI and answers with the namespace of that document's page title, with its final `/`, such as `LazyVim/Log/26/12/` for `LazyVim/Log/26/12/05-Sat`, or an empty string for a page outside any namespace. The server reads the title, which can differ from the file name when a page has `title::` or a `%` escape. `<localleader>O` types `:LsgPage `, then that namespace, and leaves the command line open for the rest of the name.

### The how-to suggests `<localleader>o` to open a page and `<localleader>O` to open a sibling

The how-to suggests `<localleader>o` for `:LsgPage`, with the mnemonic "open a page", and `<localleader>O` for the sibling, "open a page beside this one". `<localleader>` is where LazyVim's language extras put language keys, and the how-to already suggests `<localleader>t` for `:LsgTask` and `<localleader>p` keys for priorities. In Vim, `o` and `O` both open a new line, below and above, so the pair reads as the same action in two places. With LazyVim's default local leader, `\`, neither key is used by LazyVim or its extras in a Markdown buffer.

For anyone whose local leader is Space, codekiln included, these keys land on `<leader>o`, the prefix of LazyVim's overseer extra, as `<localleader>t` already lands on LazyVim's test extra. The suggested keys are a stopgap: [Issue #841 · Ship lsg's Neovim setup with LazyVim defaults](https://github.com/codekiln/logseq-gardener/issues/841) will choose keys that clash with nothing in LazyVim or its extras, whatever the local leader is.

### Leave the URL-safe warning to a follow-up change

The warning needs `:lsg/url-safe-page-names` and the suggested name from [PR #960 · warn about page names that are not URL-safe](https://github.com/codekiln/logseq-gardener/pull/960), which is still open. Building on PR #960's branch would hold this change until codekiln approves PR #960. `lsg.openPage` answers with an object, so the later change can add fields such as `unsafe` and `suggestion`, and a second argument that keeps the typed name, and leave `uri`, `title` and `exists` as they are.

### Test on a garden in a subfolder of a repository

`mise run lsp:nvim-check` copies the fixture garden into a folder of a new git repository instead of a bare temporary folder, so every Neovim check, including `:LsgPage`, runs where the garden root differs from the repository root. The Rust end-to-end tests start the server on the garden folder, as the documented configuration does.

## Risks / Trade-offs

- [Completion on every key press sends a request to the server] → The server ranks the names in memory, as it does for `[[` completion, and answers fast enough to run on every key press. On the encode garden, with codekiln's Neovim configuration, `lsg.pageNames` answered in 30 ms at the median and 65 ms at the slowest, close to the 21 ms that [lsg/Ref/Language Server/Performance](https://github.com/codekiln/logseq-gardener/blob/main/logseq-gardener-docs/pages/lsg___Ref___Language%20Server___Performance.md) records for `[[` completion.
- [After a space, completion offers only names that start with the text typed so far] → Neovim replaces only the word under the cursor, so it can insert a name only when the words before it already match. A name without spaces, such as `LazyVim/Log/26/12/`, still gets every match the server ranks.

## Resolved Questions

### 1 - Add the sibling variant?

Yes. codekiln's dated log pages make a sibling the most common new page, and the variant costs one optional argument and a key.

### 2 - Where does the empty bullet come from?

From the Neovim command, after the server answers that the file does not exist. The server writes no file and sends no edit.

### 3 - Wait for the URL-safe check to reach `main`, or go ahead without the warning?

Go ahead without the warning. [PR #960 · warn about page names that are not URL-safe](https://github.com/codekiln/logseq-gardener/pull/960) is still open, and a later change can add the warning as new fields in the answer of `lsg.openPage`, leaving the fields this change defines as they are.

## Open Questions

None.
