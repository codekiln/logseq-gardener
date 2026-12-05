## Context

Logseq Desktop makes a page in one step: type its name in search and choose Create ([`cmdk.cljs` in Logseq 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs#L500-L515)). Logseq writes no file for the new page until it holds text.

`lsg lsp` already knows everything the step needs. `GardenIndex::destinations` leads a page name to its file, an alias to the file of the page that declares it, and a name no file answers to to the file Logseq would create under `:file/name-format`, through `new_page_path`. Completion after `[[` ranks page titles, aliases, namespace parents and journal titles, and after `[[Fruit/` it puts the pages one level beneath `Fruit` first. `lsg.openJournal` shows a journal's file, or the file Logseq would create, with `window/showDocument`, and writes nothing.

What is missing is a way to reach those pieces from a name typed outside a link. codekiln's daily log names pages by date under a namespace, such as `LazyVim/Log/26/12/06-Sun`, so the next page is usually a sibling of the current one.

Some gardens sit in a folder of a repository, such as `logseq-gardener-docs/` in this one. The documented Neovim configuration passes the folder that holds `logseq/config.edn` to the server as its root, so the server reads such a garden like any other.

[Issue #957 · Warn about page names that aren't valid URL paths](https://github.com/codekiln/logseq-gardener/issues/957) adds the garden setting `:lsg/url-safe-page-names` and a function that suggests a URL-safe name. Its change, `lsp-url-safe-page-names`, is in progress in another worktree.

## Goals / Non-Goals

**Goals:**

- A person in Neovim presses one key, types a page name with completion, and lands on the page: its file, the file of the page an alias names, or a new buffer at the file Logseq would create, holding one empty bullet, with nothing on disk until they save.
- Starting a sibling of the current page takes one key, with the current namespace already typed.
- A garden that sets `:lsg/url-safe-page-names` gets the suggested name before a new page with a name that breaks the rule appears.

**Non-Goals:**

- Shipping the keys in a Neovim plugin. [Issue #841 · Ship lsg's Neovim setup with LazyVim defaults](https://github.com/codekiln/logseq-gardener/issues/841) decides the form and the final key map; this change documents Lua and suggested keys that #841 can take over.

## Decisions

### A server command that opens a page by name

`lsg.openPage` takes a page name, finds its file with `destinations`, sends `window/showDocument`, and answers with `uri`, `title` and `exists`, the same shape as `lsg.openJournal`. When several files answer to the name, it opens the first by path, as `lsg.openJournal` does. The title is the page's title for a page with a file, so an alias answers with the title of its page, and the trimmed name for a new page. An empty name is an error.

The server writes nothing. The alternative was a workspace edit that creates the file, as the code action `Create the page` does, but Neovim writes an empty file to disk when it applies a `create` operation, and the issue asks for no file until the person saves.

### The editor writes the empty bullet

The documented Neovim command puts `-` in the buffer of a new page after the server answers, when the buffer is empty, leaving it modified and unsaved. Logseq saves an empty block as `-`, and the `Create the page` code action writes the same. Doing this in the editor keeps the server free of edits to files that do not exist, which other editors handle differently.

### Completion from the server, through the command line

`lsg.pageNames` takes the typed text and answers with the names completion after `[[` would offer for it, as plain strings, at most `LIMIT` of them. The SDK gains a public way to ask for page names without a link context, which builds the same `PageLink` context the completion request builds.

`:LsgPage` is a user command with one argument and a completion function that calls `lsg.pageNames`. Neovim's command line already completes as the person types with `blink.cmp` in LazyVim, and with `Tab` without it, so the command needs no prompt window of its own. Neovim splits the argument at spaces for completion, but passes the whole argument, spaces included, to the command. The completion function therefore sends the whole argument to the server and returns each name without the part before the last word, keeping only names that start with that part.

`workspace/symbol` was the alternative source. It finds pages by a fuzzy name but leaves out namespace parents and journal dates, and ranks without the namespace levels that make `Fruit/` useful.

### The namespace of the current page

`lsg.pageNames` also takes an optional document URI and answers with the namespace of that document's page title, with its final `/`, such as `LazyVim/Log/26/12/` for `LazyVim/Log/26/12/05-Sat`, or an empty string for a page outside any namespace. The server reads the title, which can differ from the file name when a page has `title::` or a `%` escape. The second key types `:LsgPage ` followed by that namespace and leaves the command line open.

### Suggested keys

The how-to suggests `<localleader>o` for `:LsgPage`, with the mnemonic "open a page", and `<localleader>O` for the sibling, "open a page beside this one". `<localleader>` is where LazyVim's language extras put language keys, and the how-to already suggests `<localleader>t` for `:LsgTask` and `<localleader>p` keys for priorities. In Vim, `o` and `O` both open a new line, below and above, so the pair reads as the same action in two places. With LazyVim's default local leader, `\`, neither key is used by LazyVim or its extras in a Markdown buffer.

codekiln's dotfiles set the local leader to Space, the same as the leader, so for codekiln `<localleader>o` is `<leader>o`, the prefix of LazyVim's overseer extra. The how-to's existing `<localleader>t` suggestion meets LazyVim's test extra the same way, which #841 already lists as a risk. The final key map, and whether it relies on the local leader, belongs to #841.

### A name that breaks the URL-safe rule

When the garden sets `:lsg/url-safe-page-names` and the name leads to no file and is not URL-safe by #957's check, `lsg.openPage` shows nothing and answers with `exists` false, `unsafe` true and `suggestion`, the URL-safe name or null when #957's function has none. The `:LsgPage` command then asks with `vim.ui.select` whether to open the suggested name or the typed one, and runs `lsg.openPage` again with the chosen name and the option `keepName`, which skips the check. An existing page opens whatever its name, because renaming it is #957's quick fix.

This part waits for `lsp-url-safe-page-names` to reach `main`. The rest of the change does not depend on it.

### Test on a garden in a subfolder of a repository

`mise run lsp:nvim-check` copies the fixture garden into a folder of a new git repository instead of a bare temporary folder, so every Neovim check, including `:LsgPage`, runs where the garden root differs from the repository root. The Rust end-to-end tests start the server on the garden folder, as the documented configuration does.

## Risks / Trade-offs

- [Completion on every key press sends a request to the server] → The request ranks names in memory, as `[[` completion does. The check measures it on codekiln's encode garden before the pull request.
- [A name typed with spaces loses fuzzy matches after the first space, since only names with the same beginning are offered] → Matches that start differently could not replace the typed text correctly. Namespace levels, the common case, keep working.
- [The URL-safe part depends on another change] → The tasks hold it in its own group, and the pull request leaves it out if #957 has not merged, with a follow-up issue.

## Resolved Questions

### 1 - Add the sibling variant?

Yes. codekiln's dated log pages make a sibling the most common new page, and the variant costs one optional argument and a key.

### 2 - Where does the empty bullet come from?

From the Neovim command, after the server answers that the file does not exist. The server writes no file and sends no edit.

## Open Questions

None.
