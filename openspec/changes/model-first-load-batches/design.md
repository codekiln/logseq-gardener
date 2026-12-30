## Context

[PR #1674 · fix(lsp): spell a page without a file as Logseq keeps it](https://github.com/codekiln/logseq-gardener/pull/1674) and [PR #2039 · fix(lsp): spell a namespace parent without a file as Logseq keeps it](https://github.com/codekiln/logseq-gardener/pull/2039) gave a page that no file holds the spelling of the first file in Logseq's read order that refers to it. That is how Logseq's export behaves: its graph-parser CLI saves each file before it reads the next ([`parse-files`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/cli.cljs#L45-L62)). PR #2039 noted that the app loads differently and left the difference to [Issue #2038 · Logseq's first load spells a page without a file by 100-file batches](https://github.com/codekiln/logseq-gardener/issues/2038).

How the Logseq 0.10.15 app loads a garden, from its source at the `0.10.15` tag:

- The app lists the files with [`get-files`](https://github.com/logseq/logseq/blob/0.10.15/deps/common/src/logseq/common/graph.cljs), removes the ones `:hidden` hides, and orders them with [`filter-files`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser.cljs#L133-L148), which keeps `md`, `markdown`, `org`, `edn` and `css` files.
- [`parse-files-and-create-default-files-inner!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/repo.cljs#L174-L246) parses each file with `:skip-db-transact? true`, collects the results, and saves them after every 100th file and after each whiteboard. It drops the result of a file whose page title an earlier file in the load already has.
- Each file is parsed against the database as it stood before the batch. [`page-name->map`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L297-L306) keeps the spelling of a page already there, so a page an earlier batch saved keeps its spelling. A page the batch makes gets a page map from every file in the batch that refers to it, and the last one saved sets `:block/original-name`.

Two checks in the app, with `mise run parity:menu` on a probe garden, confirmed the rule. A garden of `logseq/config.edn` and pages `f000` to `f149`, where page `f<n>` writes `[[Pair <n>]]` and `[[pair <n-1>]]`, showed `pair <n>` for every pair but `Pair 098`: `logseq/config.edn` is the first file read, so `f098` is the 100th and ends the first batch. Adding four pages that sort before `f000` moved the exception to `Pair 094`, and showed that a title's namespace parent and a page with its own file follow the same rule.

## Goals / Non-Goals

**Goals:**

- Completion, the `{{namespace}}` hover, the namespace picker, advanced queries and the publisher spell a page without a file as the Logseq app shows it after a first load.
- `mise run parity:pages` and `mise run parity:logseq-export` compare `lsg` with what the app shows, not with the export's per-file order.

**Non-Goals:**

- A page with a file, and an alias, which the batches spell too: [Issue #2062 · Logseq's first load spells a page with a file by 100-file batches](https://github.com/codekiln/logseq-gardener/issues/2062), next to [Issue #1675 · Completion spells a page's title or alias differently from Logseq when files write it in several cases](https://github.com/codekiln/logseq-gardener/issues/1675).
- The app dropping a file whose title an earlier file already has. `lsg` reports such files elsewhere; modelling the drop is separate work.
- The spelling a long-running app keeps after edits since its last load. It depends on the order of past edits, which no file records; a re-index gives the first-load result.

## Decisions

**Model the app's batches, not the export's per-file order.** `.claude/rules/logseq-parity.md` defines parity as what the app shows. The batches depend only on the garden's files and `logseq/config.edn`, which `lsg` reads, so `lsg` can predict them. The alternative, recording the difference as expected in `parity:pages`, would leave completion offering a spelling the app's `[[` menu never shows. PR #2039 chose the per-file order partly because adding a file moves the batch boundaries; the app has the same property, so following it is still the faithful choice.

**One ordering, `FirstLoad::spelling_order`, replaces "first in read order".** Of the files that refer to a page, the one in the earliest batch wins, and within a batch the one read last. Each place that took the first file in read order (the index's `link_spelling`, the publisher's `reference_only::find` and `parent_spellings`) now takes the first file in this order, so the rules inside a file, such as a block's link winning over the title, stay as they were.

**Count every file the app reads, not only indexed documents.** `logseq/config.edn`, `custom.css`, Org files, whiteboards, files of only whitespace and git-ignored files each take a place in a batch. `FirstLoad::read` walks the garden as `get-files` does, drops the paths `remove-ignore-files` drops when the app opens or re-indexes a garden, applies `:hidden`, and compares the paths in Unicode normalization form C, as the app does. A path the walk did not list, such as an unsaved buffer, takes the place it would have.

**The index lists the files again only when the files on disk change.** The list sits in a cache that `replace` clears when a file it holds is created or removed, and the next spelling request walks the garden once. An editor buffer with no file changes no batch, so a new page's first keystroke walks nothing; the buffer's path takes the place it would have. When such a buffer's file is first saved or deleted, `refresh_file` clears the cache. A new Org or `css` file, which the watcher does not report, waits for the next reload, and until then each later file's place is off by one.

**The publisher counts withheld files.** A file that is private, hidden by `public:: false`, or outside the selection still takes its place in the app's batches, so the publisher counts it, though only published files give a spelling. Its content never shapes the site; only its existence and path move a boundary, as in Logseq.

**Build the parity export from the app's batches.** `.mise/tasks/parity/logseq-export/src/lsg/first_load.cljs` repeats the app's load loop with Logseq's own parser, including the dropped duplicate titles, and then calls `logseq.publishing/export`. `logseq-export.py` runs it instead of `logseq.tasks.dev.publishing`. Logseq's pinned code is unchanged.

**Read order puts `.edn` and `custom.css` paths with the built-in files.** `filter-files` groups them with `contents.`; `block_ids::read_order` now does too.

## Risks / Trade-offs

- [Adding or removing an early file changes spellings far from it.] → The app behaves the same way after a re-index; the test `an_earlier_batch_of_the_first_load_spells_a_page` covers it.
- [Spellings now differ from Logseq's per-file export.] → `parity:pages` measures against the app-batch export, and the PR records both comparisons.
- [A garden whose folder path holds `journals/`, `contents.` or `.edn` changes the app's groups, because the app compares relative paths but Logseq's CLI absolute ones.] → The export script and `lsg` both group relative paths, as the app does.
- [JavaScript sorts paths by UTF-16 code units and Rust by code points.] → They differ only between characters above U+FFFF and those from U+E000 to U+FFFF in the same position, which garden paths rarely hold.
