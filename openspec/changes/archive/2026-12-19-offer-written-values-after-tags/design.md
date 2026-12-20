## Context

After `tags::` or `alias::`, lsg lists every page in the garden, and Logseq 0.10.15 lists only the tags or aliases the garden already uses. The open question in [Issue #1212 · Completion after tags:: offers every page name where Logseq offers the tags already written](https://github.com/codekiln/logseq-gardener/issues/1212) is whether lsg should match Logseq, or keep the full list so that a person can pick any page as a new tag.

### What Logseq 0.10.15 does

All links are to Logseq's code at the `0.10.15` tag.

- Typing `::` opens the key menu. Choosing a key writes `key::` and a space, and opens the value menu, [`property-value-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L269-L294), headed "Matched property values".
- That menu calls [`frontend.search/property-value-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search.cljs#L204-L215). It lists [`get-property-values`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1407-L1443) for the key, sorted when nothing is typed and ranked by `fuzzy-search` otherwise. `property-value-search` gives `tags` and `alias` the same menu as any other key, such as `type`.
- `get-property-values` reads every block's value for the key. When a value names one page or none, the function lists the whole value. When a value names several pages, the function lists each page on its own, as `[[name]]` or `#name` when the value writes it that way. It drops blank and repeated entries.
- When nothing matches, the menu shows "Create a new property value: …", and Enter writes the typed text.
- `#` inside a value opens the page menu with every page. `[[` does too once the value menu is closed.

### What Logseq's app showed after `tags::` and `alias::`

On 2026-12-19 a script typed each entry in the Typed column below into the Logseq 0.10.15 desktop app and read the menu that opened. The garden it opened writes `tags:: alpha, [[beta gamma]]` on one page, `tags:: delta` and `alias:: Uno Alias` on another, a link to `Zebra`, a tag `#Zulu` and `color:: red`, and has a page file `Zeta`. The script and its README are in `experiments/property-value-menu/`.

| Typed | Menu |
| --- | --- |
| `tags::` | `[[beta gamma]]`, `alpha`, `delta` |
| `tags:: a` | `alpha`, `delta`, `[[beta gamma]]` |
| `tags:: del` | `delta` |
| `tags:: ze` | Create a new property value: ze |
| `alias::` | `Uno Alias` |
| `alias:: z` | Create a new property value: z |
| `color::` | `red` |
| `tags:: #zu` | `Zulu`, New page: zu |
| `tags:: [[ze`, after Escape | `Zeta`, New page: ze, `Zebra` |

Logseq keeps the tags already written and the full list of pages in separate menus. After `tags::` the menu lists the tags already written, typing `#` or `[[` opens a menu of every page, and a name typed as plain text becomes a new tag.

## Goals / Non-Goals

**Goals:**

- The completion menu after `tags::`, `alias::`, `aliases::` and a key of `:property/separated-by-commas` lists what Logseq's value menu lists.

**Non-Goals:**

- Listing values in the order Logseq's value menu uses. Logseq sorts values alphabetically when nothing is typed and ranks them with its `fuzzy-search` otherwise; lsg ranks them with Logseq's page score, as it ranks keys, so the two menus can order the same values differently. In the app check both put `alpha` first for `tags:: a`. [Issue #1260 · Completion ranks property keys and values by Logseq's page score where Logseq's menus use its older fuzzy-search](https://github.com/codekiln/logseq-gardener/issues/1260), labelled `parity`, tracks porting `fuzzy-search`.

## Decisions

### List only the values already written after `tags::` and `alias::`, as Logseq does

After `tags::`, `alias::` and the other list keys, lsg lists the values already written for the key, as Logseq does, and no longer lists every page name. A person who wants a page that no value names yet types `#` or `[[`, which list every page in lsg and in Logseq, or types the new name. Keeping the full list was the alternative: it helps a person tag with an existing page, but it makes lsg's menu differ from Logseq's, and `#` already lists every page in lsg and in Logseq.

### Replace only the name after the last comma

Logseq's value menu replaces all the text after `key::` with the chosen value, so choosing a tag deletes the tags already written on the line. lsg lists the same values but replaces only the name after the last comma, as it did before this change: choosing `fruit` in `tags:: sweet, fr` gives `tags:: sweet, fruit`.

### Split a written value as Logseq does

lsg splits each written value of a list key with the parser it already uses for `tags::` values, which reads the same names Logseq's file parser reads. When a value names one page or none, lsg offers the whole value; when a value names several pages, lsg offers each name, keeping the `[[ ]]` or `#` the value writes around it. lsg counts the lines that write each candidate and leaves out the line being typed, as it does for the values of other keys, so these values rank the same way.

## Risks / Trade-offs

- [In a garden with few tags, the menu after `tags::` is short, and a person may not know that `#` or `[[` lists every page] → Logseq's app has the same gap. The completion table in `lsg/How To/Edit a Logseq Graph in Neovim` now says to type `#` or `[[` for every page.
- [`mise run lsp:replay` asks for completion at the end of each `tags::` name written in the journals. A tag that only one line writes is on the line being typed, which lsg leaves out, so the replay reports a miss for it] → The replay reports misses and CI still passes. lsg leaves out the line being typed for the values of every key, and this change keeps that rule.
