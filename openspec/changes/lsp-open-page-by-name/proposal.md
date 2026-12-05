## Why

In Logseq Desktop, a person makes a page by typing its name in search and choosing Create. In Neovim, `lsg lsp` makes a page only from a link to it, so a person who wants a new page either writes a link somewhere first or works out the file name by hand, such as `pages/Foo___Bar-Baz.md` for `Foo/Bar-Baz`. Both break the person's flow, and the file name depends on the garden's `:file/name-format`, which the server already knows. A command that takes a page name, completes it from the names the garden already has, and opens the page or the file Logseq would create gives Neovim the same single step. [Issue #959 · Create or open a page by its Logseq name from Neovim](https://github.com/codekiln/logseq-gardener/issues/959) asks for it.

## What Changes

- A new server command, `lsg.openPage`, takes a page name and shows the page's file: the page's own file, the file of the page an alias belongs to, or the file Logseq would create, without writing it.
- A new server command, `lsg.pageNames`, answers with the page names that complete a typed name, ranked as completion after `[[` ranks them, and with the namespace of a given page, such as `LazyVim/Log/26/12/` for `LazyVim/Log/26/12/05-Sat`.
- When the garden turns on `:lsg/url-safe-page-names` ([Issue #957 · Warn about page names that aren't valid URL paths](https://github.com/codekiln/logseq-gardener/issues/957)), `lsg.openPage` answers a new page whose name is not URL-safe with the suggested name instead of showing it, so the editor can offer both.
- `lsg/How To/Edit a Garden in Neovim` gives a `:LsgPage` user command that completes page names, opens a new page's buffer holding one empty bullet, and asks about a name that is not URL-safe. It suggests a key for the command and a key that starts the name in the current page's namespace.
- `mise run lsp:nvim-check` runs `:LsgPage` with the documented configuration, on a garden in a subfolder of a git repository.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: the `lsg.openPage` and `lsg.pageNames` commands and the Neovim command that runs them.

## Impact

- `crates/logseq-gardener-lsp/src/features/commands.rs`: the two commands.
- `crates/logseq-gardener-sdk/src/index/completion.rs`: page names for a typed name outside a link.
- `tests/lsp_pages.rs`: end-to-end tests.
- `.mise/tasks/lsp/nvim-check`, `lsg/How To/Edit a Garden in Neovim`, `lsg/Ref/Command Line` and the `lsg lsp` help text.
- The URL-safe name check comes from #957's change, `lsp-url-safe-page-names`, which has to reach `main` first.
- No new dependencies.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Referential-Transparency](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Referential-Transparency.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [Search's Create item in Logseq 0.10.15's `cmdk.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs#L500-L515)
