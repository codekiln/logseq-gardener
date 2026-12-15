## Context

The published Hierarchy section and the page hover list the pages under a page. Issue [#91](https://github.com/codekiln/logseq-gardener/issues/91) asked `lsg` to list only pages with a file and to show a level with no file as a dotted-underlined link inside longer rows. `lsg` shipped that rule as its only behavior, and the parity doc listed it as out of scope.

This change records codekiln's decision of 2026-12-15 and the evidence behind it, so the question does not need to be asked again.

## Decision

Default to what the Logseq 0.10.15 app shows, and keep #91's rows as a setting. The rule codekiln follows: match Logseq by default, and offer preferences as configuration.

- `:lsg/hierarchy-rows :logseq`, the default: every namespace page under the page, including levels with no file and pages that only links name.
- `:lsg/hierarchy-rows :with-files`: only pages with a file. A level with no file stays linked inside longer rows, with the dotted underline of a generated namespace page. Example: on the lsg docs site, `lsg/How To/Publish Selected Namespaces` shows the single row `[[lsg]] / [[How To]]` with `How To` dotted-underlined ([screenshot](screenshots/lsg-with-files-publish-selected-namespaces.png), taken by codekiln).

The hover follows the same setting, since a reader of the hover and a reader of the published page should see the same rows.

## Evidence

### Logseq 0.10.15 source

- [`extract.cljc` L194-L203](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/extract.cljc#L194-L203): for a page file's title, `split-namespace-pages` creates a page for every prefix.
- [`block.cljs` L319-L322](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L319-L322): `page-name->map` sets each page's `:block/namespace` to its parent.
- [`block.cljs` L337-L372](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L337-L372): `with-page-refs` adds `split-namespace-pages` of every referenced name, so a name that only links write, and its parents, join the same chain.
- [`hierarchy.cljs` L24-L31](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/hierarchy.cljs#L24-L31) lists every page from `get-namespace-pages` ([`model.cljs` L1545-L1560](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1545-L1560), with the recursive `:namespace` rule in [`rules.cljc` L7-L12](https://github.com/logseq/logseq/blob/0.10.15/deps/db/src/logseq/db/rules.cljc#L7-L12)). No step filters by file.

### Logseq 0.10.15's export of codekiln's garden

The export's database lists 6 pages under `gitp/a/session/26/10/22-thu`: `asset`, `asset/audio`, `asset/audio/full`, `asset/audio/full/mp3`, `asset/audio/trimmed` and `asset/audio/trimmed/mp3`. The intermediate pages have no blocks. Rendered in a browser, the export's Hierarchy section shows those 6 rows ([screenshot](screenshots/logseq-0.10.15-hierarchy-22-Thu.png)).

### codekiln's observations in the Logseq app, 2026-12-15

- On a checkout of the garden that was behind `main`, the Hierarchy of `GitP/A/Session/26/10/22-Thu` showed 2 rows. That observation started this change with the belief that #91's rule matched Logseq.
- After `git pull` and a re-index, the same page showed 6 rows, matching the export. Opening `…/Trimmed` showed a page with no content; only the two `mp3` pages have files.

The 2-row result came from the old checkout, not from Logseq's rule.

## Alternatives

- **Logseq's rows only, drop #91.** Simplest, but removes a presentation codekiln uses on their own sites, where long chains of empty levels add rows a reader cannot use.
- **Keep #91 as the only behavior.** Contradicts the source, the export and the app, and the rule that `lsg` matches Logseq by default.
- **Make #91 the default and Logseq's rows the setting.** Puts codekiln's preference ahead of parity for everyone else.
- **A user-level XDG config (`~/.config/lsg/…`).** Would let one person set the preference for every garden, but `lsg` has no user config today and the published site should not depend on who builds it. The garden's own `logseq/config.edn` already holds `:lsg/...` keys, so the setting lives there. A user config can come later as its own change.

## Risks / Trade-offs

- [A garden that relied on #91's rows gets more rows after upgrading] → The release notes and Publish Options name `:lsg/hierarchy-rows :with-files`; codekiln's gardens opt in.
- [Long Hierarchy lists grow with generated levels] → The existing 100-row page limit and scroll-loaded fragments apply to both modes.
