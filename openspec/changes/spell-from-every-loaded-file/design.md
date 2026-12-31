## Context

The Logseq 0.10.15 app reads every file of a garden on its first load and saves them in batches ([`parse-files-and-create-default-files-inner!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/repo.cljs#L174-L246)). Each reference takes the spelling of a page already in the database ([`page-name->map`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L297-L306)), so the file that spells a page without a file can be any file the app reads. Publishing filters pages afterwards; it does not change a title.

`reference_only::find` and `reference_only::parent_spellings` ranked only the published files with `FirstLoad`. That was right with `--include-all --journals`, and wrong whenever the publication left out a file that writes the name.

## What the app showed

`mise run parity:menu` on logseq-encode-garden at `f1f1c65`, for each row of the issue. The `[[` menu offered `Claude/Code/MCP/json/How to`, `Gitlab/How To`, `Person/Zack Steinkamp/Blog`, `Typescript`, `Zsh`, `rulesync/Skill`, `vim/Mode`, `Provider`, `Sample`, `Syncthing`, `Via` and `Work`, which is the issue's "Logseq app" column. For `contents` it offered `Contents`, which `lsg` already shows.

- With `--journals`, `lsg publish --include-all` already gave all 12 the app's spelling. Without it, it gave the issue's `lsg` column, because the journals that spell these pages were not published.
- The issue's likely cause, a later file that repeats a page title being left out of the first load, does not explain these rows. In that garden only `CLAUDE.md` and `README.md` files repeat a title, and none of them writes any of the 13 names.
- `contents`: Logseq titles a file at `pages/contents.*` `Contents` ([`get-page-name`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/extract.cljc#L30-L63)). The parity export passes absolute file paths, so this check never matches there, and only the export shows `contents`. That is a harness fix, tracked in its own `parity` issue.

## Goals / Non-Goals

**Goals:**

- A reference-only page and a generated namespace page take the app's spelling under any selection.

**Non-Goals:**

- Change which pages exist. A name still needs a published reference, and a name that only an unpublished file writes still makes no page.
- Fix the parity export's `contents` title.

## Decisions

### Spell from every loaded file, decide existence from published files

`find` now runs its ranking twice: once over the published files, to find the names and the published file each page names as its source, and once over every file the app loads, limited to those names, to find the spelling. A name that no loaded file writes keeps its published spelling, which only happens when a caller passes fewer loaded files than published ones. `parent_spellings` takes every garden file with its page title instead of only the published pages.

The publisher passes `Garden::documents`, which holds every file `lsg` reads after files hidden by `:hidden` and shadowed files are removed, the same files `FirstLoad` places.

Alternative: record the difference as expected in `parity:pages`. Rejected, because parity means what the app shows, and `--include-all` without `--journals` is the publisher's default.

### A withheld or unselected file can change only the letter case

A file withheld by `public:: false`, or outside the selection, can now change the letter case of a published page's title. It adds no page, no reference and no text. Logseq's own publishing export spells from the same full database, so it shows the same letter case.

### Page cases

- A page that only links, tags or property values name: scenarios in `reference-only-pages`.
- A namespace parent with no file: scenario in `published-namespace-hierarchy`.
- A page with a file, and a name written in another letter case from its title: `title_spellings` already spells these from every file, unchanged here.
- An alias: `title_spellings` spells alias names from every file, unchanged here.
- A journal with a file keeps the title its date gives; a date with no journal file takes the journal title format's title, so no file's spelling applies.
- A page hidden by `:hidden`: the app does not read the file, and `Garden::documents` leaves it out, so it spells nothing. A page with `public:: false` is read, so it spells pages, as the decision above says.
- A property key's page and the pages Logseq creates in every graph: a property key counts as a reference in lower case wherever it is written, and a built-in page keeps Logseq's spelling, both unchanged.

## Risks / Trade-offs

- [The spelling pass reads every loaded file's names, not only the published ones] → It stops once every wanted name has a spelling, and `--include-all --journals` already read every file. Publishing the large garden took no noticeably longer.
- [`lsg preview` re-renders an edited page alone when its names still resolve, so an edit to an unpublished file can change a spelling the preview does not show until the next full build] → The preview watches published files; a full build gets it right.
