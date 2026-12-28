## Why

A person who types after `key::` in Logseq sees the keys or values in an order they come to expect, and lsg should show the same order so a habit carries over. Logseq 0.10.15's property menus rank with its fuzzy-search, a score that rewards characters matched in a row and an exact substring, and they list everything sorted when nothing is typed ([`search.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search.cljs#L191-L215)). lsg ranks property candidates as it ranks page names instead: an exact match first, then names that start with the typed text, then by how often the garden writes each one. The two orders agree on the first candidate in small cases and differ after it, as #1260 found while settling #1212. Porting the menu's own ranking is the smaller and more faithful choice than tuning the page-name ranking to imitate it; the design's Context compares the two.

## What Changes

- Property key and property value completion rank candidates with Logseq 0.10.15's `fuzzy-search`: the highest score first, ties in sorted order, and a candidate that scores zero left out.
- When the typed text is blank, or holds only characters Logseq drops from a query, the candidates are every key or value in sorted order.
- The groups for an exact match and a prefix match, and the tie-break by how many lines write a key or value, no longer apply to property candidates. Page name completion keeps its own ranking.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the requirement "Property candidates" changes how keys and values are ranked.

## Impact

- `crates/logseq-gardener-sdk/src/index/completion.rs`: the ranking of property key and value candidates, and its tests.
- The Properties page of the Logseq-Desktop-in-Neovim audit and the user guide where it describes the order of the property menus.
