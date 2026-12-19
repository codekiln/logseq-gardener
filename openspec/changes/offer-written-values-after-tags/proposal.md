## Why

In LazyVim, completion after `tags::` or `alias::` lists every page in the garden, so a person picking a tag sees pages that were never used as tags. Logseq 0.10.15's menu after `key::` lists only the values the garden already writes for that key, for `tags` and `alias` as for any other key. A person tags with a new page there by typing its name, or with `#` or `[[`, which open the full page menu. The issue that reported this asked whether a list of every page helps more. A headless check of the app settled it: Logseq keeps the two menus apart, and lsg already offers the full page menu after `#` and `[[` inside a value. lsg follows the app. The design's Context holds the source and the check.

## What Changes

- After `tags::`, `alias::`, `aliases::` and a key of the garden's `:property/separated-by-commas`, completion offers the values written for that key, each name of a list on its own, as Logseq's menu shows them. It still completes the name after the last comma.
- Completion no longer offers every page name in such a value. `#` and `[[` inside the value still offer every page.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the requirement "Property candidates" offers written values for every key, and says how a list value splits into names.
- `language-server`: the scenario of "Answer completion requests" that checks blink.cmp's order types `tags:: [[mise file task`, and the requirements "Offer the pages Logseq makes for property keys in completion" and "Offer Logseq's built-in pages in completion" no longer name a `tags::` value.

## Impact

- `crates/logseq-gardener-sdk/src/index/completion.rs`: the context for a list value and its candidates.
- `tests/lsp_completion.rs`, `tests/nvim/completion_order.lua` and the SDK's completion tests.
- The completion tables in the docs pages `lsg/Ref/Command Line` and `lsg/How To/Edit a Logseq Graph in Neovim`.
- `logseq-gardener-docs`: a journal entry.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
