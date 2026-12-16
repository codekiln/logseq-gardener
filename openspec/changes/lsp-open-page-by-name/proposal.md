## Why

In Logseq Desktop, a person makes a page by typing its name in search and choosing Create. In Neovim, `lsg lsp` makes a page only from a link to it, so a person who wants a new page either writes a link somewhere first or works out the file name by hand, such as `pages/Foo___Bar-Baz.md` for `Foo/Bar-Baz`. Both break the person's flow, and the file name depends on the garden's `:file/name-format`, which the server already knows. With `:Lsg page`, a person in Neovim gets the same single step: type a page name, pick it from the names the garden already has, and land on the page, or on a new buffer at the file Logseq would create. [Issue #959 · Create or open a page by its Logseq name from Neovim](https://github.com/codekiln/logseq-gardener/issues/959) asks for it.

## What Changes

- A new server command, `lsg.openPage`, takes a page name and shows the page's file: the page's own file, the file of the page an alias belongs to, or the file Logseq would create, without writing it.
- A new server command, `lsg.pageNames`, answers with the page names that complete a typed name, ranked as completion after `[[` ranks them, and with the namespace of a given page, such as `LazyVim/Log/26/12/` for `LazyVim/Log/26/12/05-Sat`.
- lsg's Neovim plugin, from [Issue #841 · Ship lsg's Neovim setup with LazyVim defaults](https://github.com/codekiln/logseq-gardener/issues/841), gives `:Lsg page`, which completes page names and opens a new page's buffer holding one empty bullet. `<localleader>p` starts the command, and `<localleader>P` starts it with the current page's namespace.
- `mise run lsp:nvim-check` runs `:Lsg page` with the plugin's defaults, on a garden in a subfolder of a git repository.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: the `lsg.openPage` and `lsg.pageNames` commands and the Neovim command that runs them.

## Impact

- `crates/logseq-gardener-lsp/src/features/commands.rs`: the two commands.
- `tests/lsp_pages.rs`: end-to-end tests.
- `.mise/tasks/lsp/nvim-check`, `lsg/How To/Edit a Garden in Neovim`, `lsg/Ref/Command Line` and the `lsg lsp` help text.
- [Issue #962 · Offer the URL-safe name when :LsgPage creates a page](https://github.com/codekiln/logseq-gardener/issues/962) tracks the warning about a page name that breaks the garden's URL-safe rule. A developer can add the warning once [PR #960 · warn about page names that are not URL-safe](https://github.com/codekiln/logseq-gardener/pull/960) is on `main`.
- No new dependencies.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [Search's Create item in Logseq 0.10.15's `cmdk.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs#L500-L515)
