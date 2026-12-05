## Context

`lsg lsp` reads each `key::` line as an occurrence whose target is `Target::Property(key)`, with the key in lower case. `gr` on a key lists every line that writes the key, and rename changes the key across the garden. `GardenIndex::destinations` answers a property target with no destination, and `GardenIndex::summary_at` answers it with no summary, so `gd` and `K` on a key do nothing.

Logseq 0.10.15 draws a property key with [`property-cp`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2026-L2042). When `:property-pages/enabled?` is `true` or missing, the key is a page reference to the page named after the key; otherwise it is plain text. [`extract-properties`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L204-L223) names that page by the key in lower case with each space and `_` turned into `-`, and reads `custom_id` and `custom-id` as `id`.

## Goals / Non-Goals

**Goals:**

- `gd` on a key opens the key's page, and `K` shows its summary, with no change to codekiln's configuration.

**Non-Goals:**

- Changing `gr` on a key. It keeps listing the lines that write the key, which rename depends on.
- Leaving out keys Logseq hides, such as `id::` and `collapsed::`. Logseq draws no link for them, but a link to their page harms nothing in Neovim.

## Decisions

### Answer a property target with the key's page

`GardenIndex::destinations` and `GardenIndex::summary_at` turn `Target::Property(key)` into the page name `extract-properties` gives and answer as they do for `Target::Page`. The handlers in `crates/logseq-gardener-lsp` already pass the answers on, and the hover range is the key's range.

### Read `:property-pages/enabled?` into `GardenSettings`

`GardenSettings::property_pages` is `true` when the key is missing, `true` or `nil`, as Logseq's `(contains? #{true nil} …)` reads it. When it is `false`, both requests answer as they did before.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on the encode garden:

- On `see-also` in the first line of `My/AI/Rule/State the Positive`, `K` showed `**see-also**` with `This page has no file. Go to definition opens pages/see-also.md.`, and `gd` opened a new buffer for `pages/see-also.md`. No file was written.
- On `type` in `type:: Project Milestone`, `K` showed the page `Type` with its alias `Types`, and `gd` opened `pages/Type.md`.
- The v0.0.98 release answered both requests with nothing.

On the `type::` key, 50 hover requests took 14.81 ms at the median and 15.18 ms at the 95th percentile, most of it counting the references of the page, as hover on a link to it does. Definition took 0.05 ms at the median.

## Risks / Trade-offs

- [A garden of many keys sees new pages offered by `gd`] → `gd` creates no file, as for any link to a page without one.

## Resolved Questions

### 1 - Should `gd` on a key list the lines that write it?

No. `gr` already lists them, and Logseq's click on a key opens the key's page.

## Open Questions

None.
