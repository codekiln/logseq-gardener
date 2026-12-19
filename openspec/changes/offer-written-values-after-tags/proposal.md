## Why

In LazyVim, completion after `tags::` or `alias::` lists every page in the garden, so a person picking a tag sees pages that were never used as tags. Logseq 0.10.15's menu after `key::` lists only the values the garden already writes for that key, for `tags` and `alias` as for any other key. A person tags with a new page there by typing its name, or with `#` or `[[`, which open the full page menu. [Issue #1212 · Completion after tags:: offers every page name where Logseq offers the tags already written](https://github.com/codekiln/logseq-gardener/issues/1212) asked whether a list of every page would help a person more. Running the Logseq app headless showed that it keeps written values and every page in separate menus. lsg already lists every page after `#` and `[[` inside a value, so lsg now matches the app. The Context section of [design.md](design.md) cites Logseq's source and shows what the app listed.

## What Changes

- After `tags::`, `alias::`, `aliases::` and a key of the garden's `:property/separated-by-commas`, completion offers the values written for that key, each name of a list on its own, as Logseq's menu shows them. It still completes the name after the last comma.
- Completion no longer offers every page name in such a value. `#` and `[[` inside the value still offer every page.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: "Property candidates" now says that the index offers the values written for every key, `tags` and `alias` included, and how it splits a list value into names.
- `language-server`: in the scenario "LazyVim keeps the server's order" of "Answer completion requests", `mise run nvim:lazyvim-check` now types `tags:: [[mise file task`. "Offer the pages Logseq makes for property keys in completion" and "Offer Logseq's built-in pages in completion" now cover `[[` and `#` only.

## Impact

- `crates/logseq-gardener-sdk/src/index/completion.rs`: the context for a list value and its candidates.
- `tests/lsp_completion.rs`, `tests/nvim/completion_order.lua` and the SDK's completion tests.
- The completion tables in the docs pages `lsg/Ref/Command Line` and `lsg/How To/Edit a Logseq Graph in Neovim`.
- `logseq-gardener-docs`: a journal entry.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
