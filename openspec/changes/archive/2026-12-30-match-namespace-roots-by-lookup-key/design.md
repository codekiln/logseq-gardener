## Context

`NamespaceSelection` selected a page when its title equalled an included root, or continued it after a `/`, comparing letter for letter. The requirement said so, and its "Case distinction" scenario left `my/ai` out of `--include My/AI`.

How Logseq 0.10.15 finds the pages under a namespace, from its source at the `0.10.15` tag:

- [`page-name-sanity-lc`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util.cljs#L162-L165) gives every page its `:block/name`: the name lower-cased, with one slash removed from each end and Unicode normalized. It trims no spaces.
- [`get-namespace-pages` and `get-namespace-hierarchy`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1545-L1580) build the namespace tree: they look the namespace up by `page-name-sanity-lc` and follow `:block/namespace`, which links pages by `:block/name`. A page whose title is `live/set/track/commentary` therefore sits under `Live/Set/Track`.

`lsg`'s other namespace features already compare this way: the `{{namespace}}` hover and picker (`GardenIndex::namespace_tree`), completion, the published Hierarchy section (`NamespaceIndex`) and the generated namespace pages all use `lookup_key`. Namespace selection was the only one that compared letter for letter.

## Goals / Non-Goals

**Goals:**

- `--include` and `--exclude` select the pages that Logseq's namespace tree shows under each root.

**Non-Goals:**

- How a page is titled. [PR #2079](https://github.com/codekiln/logseq-gardener/pull/2079) settled that.
- `--include-tag`, which already matched tags in any letter case.

## Decisions

**Compare the lower-cased, NFC-normalized name, keeping spaces.** The policy stores each root's key and compares it with the candidate's key, using `page_names::reference_key`, which is `page-name-sanity-lc` for a name as written. `lookup_key` would trim the spaces at the ends of a name, but a candidate such as ` Spaced` or the segment `Obsidian ` is a different page in Logseq, so trimming would select pages Logseq keeps apart. A root never has such spaces, because construction rejects them. The alternative, keeping exact matching and asking readers to type each spelling, would make the publication depend on which file Logseq happened to read last, which no reader can predict.

**Exclusion uses the same comparison.** An exclusion meant to withhold `My/Private` should also withhold a page titled `my/private/note`; otherwise a lower-case reference could publish a private page.

How each kind of page that `.claude/rules/logseq-parity.md` lists meets the selection:

- A page with a file is selected by its title's key. Scenario "Case distinction".
- A page that only links, tags or a property value name, and a namespace parent with no file, never pass through the selection: the publisher makes them from the published pages that refer to them, so the comparison doesn't reach them.
- An alias doesn't select its page, as `lsg/Ref/Selection-and-Visibility` says; the selection reads only the title.
- A journal is published by `--journals`, not by namespace selection.
- A page hidden by `public:: false` or `:hidden` is withheld after selection by `PublicPages`, which this change leaves alone.
- The pages Logseq makes for property keys and in every graph, such as `TODO` and `Contents`, are selected like any other title when they have a file, and otherwise are not pages the selection sees.

## Risks / Trade-offs

- [A publication built with `--include Live` can now gain pages titled `live/…`.] → Those are the pages the Logseq app shows under `Live`, which is what the reader asked for. `--exclude` covers a page they want to leave out, in any letter case.
