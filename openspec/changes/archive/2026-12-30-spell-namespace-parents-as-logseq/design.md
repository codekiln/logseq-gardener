## Context

[PR #1674 · fix(lsp): spell a page without a file as Logseq keeps it](https://github.com/codekiln/logseq-gardener/pull/1674) taught the language server Logseq's spelling for names that links write: the first file in Logseq's read order that refers to the page spells it. It left out the namespace parents of page titles. Completion offered those from the title that sorts first, the `{{namespace}}` hover from the first prefix in key order, and the publisher's generated namespace pages from the smallest string, so `Rulesync/Skill` sorted ahead of `rulesync/Skill` whatever Logseq kept.

How Logseq 0.10.15 spells such a parent, from its graph parser at the `0.10.15` tag:

- When Logseq reads a file, [`extract-pages-and-blocks`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/extract.cljc#L194-L200) splits the file's title into its namespace parents with [`split-namespace-pages`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util.cljs#L116-L125) and makes a page map for each one with `page-name->map`. [`with-page-refs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L337-L372) does the same for each name a block writes.
- [`page-name->map`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L297-L306) looks the page up in the database first and keeps its `:block/original-name` when it exists. So a file read later never respells a parent an earlier file made.
- [`parse-file`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser.cljs#L71-L130) transacts the file's pages, then its blocks, whose references carry their own page maps. Within one file a name a block writes therefore replaces the spelling the title gave, and among blocks the last one wins, as PR #1674 found.
- [`filter-files`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser.cljs#L133-L148) sets the read order: journals newest first, then the built-in files, then the rest by path. The graph-parser CLI that Logseq's export uses transacts each file before it reads the next ([`parse-files`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/cli.cljs#L45-L62)).

A probe garden with one file pair per case, exported by Logseq 0.10.15 through `mise run parity:pages`, showed each rule: a journal link ahead of a later title, a block ahead of its own file's title, an earlier link ahead of a later title, an earlier title ahead of a later link, and the earlier of two titles.

## Goals / Non-Goals

**Goals:**

- Completion, the `{{namespace}}` hover, the namespace picker, advanced queries and the publisher spell a title's namespace parent without a file as Logseq's export does.
- One rule in the index and the publisher, so they agree whenever every file is published.

**Non-Goals:**

- The title of a page with a file, or an alias, that an earlier file writes in another case: [Issue #1675 · Completion spells a page's title or alias differently from Logseq when files write it in several cases](https://github.com/codekiln/logseq-gardener/issues/1675).

## Decisions

**A title's parents count as references from its file.** The index records, for each parent key, the documents whose titles sit under it, and `link_spelling` takes them with the documents that write the name. The first document in read order then gives the spelling it recorded when it read the file: a block's spelling when a block names the parent, otherwise the title's. The alternative, a second rule just for title parents, would have to repeat the read order and the block-over-title rule, and could drift from the one for links.

**The publisher gets the same rule as a function, over the files it publishes.** `reference_only::parent_spellings` walks the published documents in read order and returns the spelling of each wanted prefix. Logseq's export takes spellings from every file in the graph, so a withheld or unselected file that refers to a parent first can make the site spell it differently from Logseq and from completion. The publisher's reference-only pages already read only published files, so that nothing on the site depends on a file readers can't see; generated namespace pages follow the same choice. A prefix keeps the spaces at the ends of its segments, so a spelling replaces it only when it names the same page. `namespace_destinations` uses it before it gives routes, so a readable URL's folder follows the title. The Hierarchy section's `NamespaceIndex` takes these titles for its prefix rows.

**Advanced queries use the kept spelling.** A page no file holds took its lower-cased lookup key as `:block/original-name`, and a title's parent took the first title's text. Both now take the index's kept spelling, which `.claude/rules/logseq-parity.md` asks for when a missing case touches another capability.

**An open buffer can respell a cached parent.** Completion keeps its page names without the open buffers and adds what the buffers write per request. A buffer that links a name under a parent can change the parent's spelling, so a buffer's name replaces a cached namespace parent spelled differently.

**Follow the export's per-file order, not the app's batches.** On a first load the Logseq app parses files the same way but transacts them in batches of 100 files ([`parse-files-and-create-default-files-inner!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/repo.cljs#L174-L246)). Within one batch a later file's spelling replaces an earlier one's; across batches the earlier batch wins. Every later edit goes through the per-file path. The batch result depends on where the 100-file boundaries fall, which moves whenever a file is added before it, so no reader could predict it, and the export, which codekiln publishes and `parity:pages` checks, uses the per-file order. `lsg` follows the per-file order. [Issue #2038 · Logseq's first load spells a page without a file by 100-file batches](https://github.com/codekiln/logseq-gardener/issues/2038) records the difference, as `.claude/rules/logseq-parity.md` asks.

## Risks / Trade-offs

- [The spelling now depends on file paths and journal dates, so adding an earlier journal can change a published route's folder.] → This matches Logseq's own pages, and the old-URL redirect option still covers routes that move.
- [The publisher tests that asserted the old smallest-spelling rule had to change.] → They now assert Logseq's read order, with the reason in a comment.
- [A withheld file can make the site spell a parent differently from Logseq.] → Only the letter case differs, and the alternative would let a private file shape the published site.
