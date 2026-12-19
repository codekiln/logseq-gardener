## Context

[Issue #1212 · Completion after tags:: offers every page name where Logseq offers the tags already written](https://github.com/codekiln/logseq-gardener/issues/1212) asked whether lsg should follow Logseq's menu after `tags::` and `alias::`, or keep offering every page name because a person often tags with a page that no `tags::` value names yet.

### What Logseq 0.10.15 does

All links are to Logseq's code at the `0.10.15` tag.

- Typing `::` opens the key menu. Choosing a key writes `key::` and a space, and opens the value menu, [`property-value-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L269-L294), headed "Matched property values".
- That menu calls [`frontend.search/property-value-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search.cljs#L204-L215). It lists [`get-property-values`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1407-L1443) for the key, sorted when nothing is typed and ranked by `fuzzy-search` otherwise. No key is treated apart: `tags` and `alias` get the same menu as `type`.
- `get-property-values` reads every block's value for the key. A value that names one page or none gives its whole text. A value that names several pages gives one entry per page, written `[[name]]` or `#name` when the value writes it so. It removes blank and repeated strings.
- When nothing matches, the menu shows "Create a new property value: …", and Enter writes the typed text.
- `#` inside a value opens the page menu with every page. `[[` does too once the value menu is closed.

### A check of the app

On 2026-12-19 a script drove the Logseq 0.10.15 Linux app headless on a small garden: `tags:: alpha, [[beta gamma]]` in one page, `tags:: delta` and `alias:: Uno Alias` in another, a link to `Zebra`, a tag `#Zulu`, a page file `Zeta` and `color:: red`. The script and its README are in `experiments/property-value-menu/`. The app showed:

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

So Logseq answers the issue's question with two menus. The value menu offers the tags already written; `#` and `[[` offer every page, and a new name typed as plain text becomes a new tag.

## Goals / Non-Goals

**Goals:**

- The completion menu after `tags::`, `alias::`, `aliases::` and a key of `:property/separated-by-commas` lists what Logseq's value menu lists.

**Non-Goals:**

- Ranking values by Logseq's older `fuzzy-search`, and listing them sorted when nothing is typed. lsg ranks values as it ranks keys, by Logseq's page score in groups. The app check above put `alpha` first for `a` in both. A separate issue can port `fuzzy-search` for keys and values together.

## Decisions

### Follow Logseq's menu

lsg offers the values written for the key, as Logseq does, and stops offering every page name in such a value. A person who wants a page that no value names types `#` or `[[`, which already offer every page in lsg, or writes the new name, as in Logseq. Keeping every page name was the other choice. It helps a person tag with an existing page that is not yet a tag, but it makes the menu differ from the app, and `#` already covers that need in both.

### Complete one name of a list

Logseq's value menu matches the whole text after `key::` and replaces it with the chosen value. lsg keeps completing the name after the last comma, as it did, so choosing a value in `tags:: sweet, fr` keeps `sweet`. What the menu lists is the same; only what a choice replaces differs, and Logseq's way would delete the names already written.

### Split a written value as Logseq does

The index already stores each property line's value per key. For a list key, the candidate step reads each stored value with the existing parser of `tags::` values, which gives the names Logseq's file parser reads. A value with at most one name gives its whole text; a value with several gives each name, bracketed or tagged as written. The count of a candidate is the number of lines that write it, so ranking and the rule that leaves out the line being typed work as for other keys.

## Risks / Trade-offs

- [A garden with few tags gives a short menu, and a person may not know to type `#` for every page] → This is Logseq's behavior, and the docs' completion page can say so when a tutorial covers properties.
- [`lsp:replay` asks for completion after the whole of each `tags::` name in the journals, and a name written once is the line being typed] → The replay reports misses without failing CI; the change keeps the rule that leaves out the line being typed, as for other keys.
