## Context

Logseq 0.10.15 draws `{{namespace X}}` as `Namespace X` followed by a nested list of the pages under `X` ([`macro-cp`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1464-L1486), [`namespace-hierarchy`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1443-L1462)). It takes the macro's first argument, drops a link's brackets and lower-cases it, then lists every page whose namespace chain reaches `X`, each labelled by the last segment of its name and each level sorted by name ([`get-namespace-hierarchy`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1545-L1580)).

`GardenIndex` already keeps a `NamespaceIndex` of every document's title and the namespace parents those titles imply. The published site's Hierarchy section reads it. `lsg lsp` answers hover and find references on links and on `{{query …}}`, and treats the text of any other macro as plain text.

## Goals / Non-Goals

**Goals:**

- `K` on the macro in Neovim shows the tree Logseq draws, and `gr` lists the pages so the reader can open one, with no change to codekiln's configuration.

**Non-Goals:**

- Pages that only links name and that have no file, such as `[[Fruit/Quince]]`. Logseq lists them, since each link creates a page in its database. `NamespaceIndex` holds only documents' titles, and adding the names of links would change the published Hierarchy section too.
- Drawing the tree in the buffer itself, such as with virtual text.

## Decisions

### Read the tree from `NamespaceIndex`

`GardenIndex::namespace_tree` asks `NamespaceIndex::descendants_of` for every name under the namespace, including namespace parents without a file, which Logseq creates as pages. It sorts the names segment by segment, ignoring letter case, so each page comes before the pages under it, as Logseq's tree does. Sorting whole names would put `Fruit/Apple pie` between `Fruit/Apple` and `Fruit/Apple/Red`, since a space sorts before `/`.

### Share the macro scanner with `{{query …}}`

`queries.rs` found a `{{query …}}` under the cursor with a scanner that counts nested braces. The scanner now takes the macro's name, and both macros use it.

### Hover and references answer before links

The server checks for a namespace macro before it looks for a link or a query. The parser keeps no link inside a macro as an occurrence, so `[[Fruit]]` inside the macro would otherwise answer nothing on hover and the current page's references on `gr`.

### Locations at the start of each file

`gr` gives the start of each page's file, as it does for a `{{query …}}` that returns pages. A namespace parent without a file has no place to open, so it has no location; hover still lists it.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on the encode garden's `Py` page, which holds `{{namespace Py}}`:

- `K` on the macro opened a float that starts `Namespace **Py**`, then `- asyncio`, `  - How To`, `    - Use gather and await to wait for multiple futures`, `- Dataclass`, with each level sorted by name.
- `gr` on the macro listed 31 page files, from `pages/Py___asyncio___How To___Use gather and await to wait for multiple futures.md` to `pages/Py___Zen of Python___Quote___Special Cases Do Not Break the Rules.md`. Namespace parents without a file, such as `Py/asyncio`, appear in the float and not in the list.
- With the installed v0.0.83, hover on the macro answered nothing, and `gr` listed the links to the `Py` page.
- On this garden of 10,769 pages and journals, hover took 0.26 ms and references 0.34 ms, each measured once from Neovim's `request_sync`.

## Risks / Trade-offs

- [A namespace with many pages makes a long hover] → Neovim's hover float scrolls, and the list is what Logseq draws in the page.

## Resolved Questions

### 1 - Should hover show full page names or the last segment?

The last segment, as Logseq labels each page in its tree. The indentation shows the rest of the name, and `gr` shows the full file names.

## Open Questions

None.
