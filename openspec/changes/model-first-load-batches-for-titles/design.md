## Context

`model-first-load-batches` added `FirstLoad`, which lists the files the Logseq 0.10.15 app reads on its first load and gives each its batch of 100, and used it for pages without a file. A page with a file and an alias name still followed Logseq's export, which saves one file at a time: `title_spellings::spell_titles_as_logseq` let the first file read that refers to a page spell it, and only when the page's own file referred to itself.

In the app, the page's own file saves a page map with its title, and every file after it in the batch saves its own page map for each page it refers to. Each file parses against the database as it stood before the batch, so a page an earlier batch saved hands its spelling to every reference ([`page-name->map`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L297-L306)). Within one transaction the last page map wins.

Checked with `mise run parity:menu` on a probe garden of `logseq/config.edn` and pages `p000` to `p149`: the `[[` menu showed `BAR`, `file probe`, `dee probe`, `Ctl Probe`, `self probe`, `Late Probe`, `Ali Probe` and `Baz Probe`, each as the rule below predicts. The alias fixture `alias-spelling-reference` showed `Runtime`, `Widget` and `GADGET`.

## Goals / Non-Goals

**Goals:**

- The publisher titles a page with a file, and spells an alias name, as the app does after its first load.
- `lsg preview` keeps matching a fresh build when an edit respells another page's title.

**Non-Goals:**

- Give the language server's index title spellings, so completion offers the app's titles. [Issue #1675 · Completion spells a page's title or alias differently from Logseq when files write it in several cases](https://github.com/codekiln/logseq-gardener/issues/1675) does this, with the rule here.

## Decisions

### Model the batches for titles in the publisher's title pass

For each page and each title key that some file writes in another spelling, the pass finds the files from the page's own file onward in its batch that refer to the page. When none does, the title stays. Otherwise the database's spelling before the batch wins when there is one, Logseq's own spelling for a built-in page or the first earlier-batch file in `FirstLoad::spelling_order`; failing that, the last of those files read. This reuses `FirstLoad` and `last_spellings`, so there is one model of the batches and one rule inside a file.

Alternatives: recording the batches as an expected difference in `parity:pages` was rejected for the reason `model-first-load-batches` gives: parity means what the app shows, and the batches depend only on files `lsg` reads.

### Spell an alias name with no file by the spelling order of other pages without a file

An alias name that is no page's title is a page without a file, so it now ranks files with `FirstLoad::ranked`, as reference-only pages do, instead of the export's read order.

### Prepare the preview again when an edit can respell another page

`lsg preview` renders an edited page alone when the names it writes still resolve to published pages. An edit can now change another page's title, so the preview prepares again when a changed name writes another page's title in another spelling and the edited file is read after that page in its batch, or when that page's title is already respelled. A changed name in the title's own spelling, for a page an earlier batch saved, can also respell it; the next full build gets that right.

### Page cases

- A page with a file, a name in another letter case, and a page Logseq creates in every graph: scenarios in `markdown-page-titles`.
- An alias: scenarios in `garden-graph`.
- A page that only links, tags or a property value name, and a namespace parent with no file: `model-first-load-batches` gave these the batches; this change adds nothing.
- A journal, with a file or without: a journal keeps the title its date gives, because Logseq turns a journal's name into its title format before it looks the page up.
- A page hidden by `:hidden`: the app does not read it, so it takes no place in a batch. A page hidden by `public:: false` is still read and still spells pages; publishing withholds it afterwards.

## Risks / Trade-offs

- [Namespace selection treats `Live` and `live` as different roots, so a page whose title a lower-case reference respells can leave `--include Root`] → Logseq's own namespace tree ignores case. [Issue #2080 · Namespace selection drops a page whose title Logseq spells in lower case](https://github.com/codekiln/logseq-gardener/issues/2080) proposes matching namespace roots by lookup key; `--include-all` is unaffected.
- [The app leaves out a later file whose page title an earlier file already has, references and all] → `lsg` keeps both pages; [Issue #2081 · lsg publish titles some namespace and reference-only pages differently from the Logseq app](https://github.com/codekiln/logseq-gardener/issues/2081) checks whether this explains the titles still left.
- [Each file that writes a respellable title is parsed for its references once more] → the pass reads a file at most once and only for titles some file writes in another spelling.
