## Context

`GardenIndex::problems` lists the problems of one document from what the index holds: block references without a block, block ids that several blocks write and page embeds without a file. The server publishes that list as diagnostics for each open document, and computes it again for every open document after each change to the index.

The index holds Markdown files beneath `pages/` and `journals/`. It reads no file beneath `assets/`.

These facts shape the design:

- Logseq reads a link destination as a local asset when it holds no `://` and matches `^[./]*assets`: [`local-relative-asset?` in `deps/common/src/logseq/common/config.cljs`](https://github.com/logseq/logseq/blob/master/deps/common/src/logseq/common/config.cljs).
- Logseq then strips the leading run of `.`, `/` and `\`, decodes percent escapes and joins the rest to the garden root: [`resolve-asset-real-path-url` in `src/main/frontend/handler/assets.cljs`](https://github.com/logseq/logseq/blob/master/src/main/frontend/handler/assets.cljs). So `../assets/a.png`, `assets/a.png` and `/assets/a.png` name the same file from any page.
- Neovim registers file watchers on macOS and Windows and reports the files that change. On Linux it leaves watching to the server by default.

## Goals / Non-Goals

**Goals:**

- Mark each link and image whose asset file does not exist, in the page that holds it.
- Take the mark away when the file appears, while the page's text stays the same.

**Non-Goals:**

- Check a destination outside `assets/`, such as a relative link to another Markdown file or a `file://` URL.
- List asset files that no page links to.
- Offer a code action that removes or repairs the link.

## Decisions

### The index records the links, and the problems query asks the file system

`extract` records an `AssetLink` for each link or image whose destination names a file in `assets/`: its source range and the file's path relative to the garden root. `GardenIndex::problems` then calls `Path::exists` for each asset link of the one document it was asked about.

The alternative is a list of the asset files in the index, read at load and kept current by the watcher. The encode garden's `assets/` folder holds thousands of files that no open page links to, and a client that watches no files would leave that list stale. One `exists` call per link costs about a microsecond and is always right at the moment of the question.

### A destination names an asset as Logseq reads it

`asset_file` takes a destination that holds no `://`, drops the leading run of `.` and `/`, and requires `assets/` next. It decodes percent escapes when they spell UTF-8 and keeps the text as written otherwise. A destination that names no file, such as `../assets/`, and one that leaves the folder through `..` give no asset link.

### The problem is a warning with the code `missing-asset`

The page still opens and every other block still renders in Logseq, as with a page embed without a file, which is a warning too. The message names the file by its path from the garden root, `The asset file assets/photo.png does not exist`, so a person can see which name Logseq looks for when the link is written with escapes.

### A file that exists in any form counts

`Path::exists` follows symlinks, so a file that a symlink or a mounted folder supplies counts as there. A folder at the path counts too. The publisher is stricter about symlinks, for safety when it copies files; the editor only says whether Logseq would find something.

### The server watches `assets/` and computes the diagnostics again

The watcher registration gains the pattern `assets/**`, and the server's own watcher follows `assets/` recursively. An event for a path beneath `assets/` changes no document, so the server skips the index and runs the same diagnostics refresh that follows every index change. That refresh computes the problems of each open document and of each document with a published problem, and sends the lists that changed.

## Risks / Trade-offs

- [A garden whose asset files live in storage that is not mounted shows a warning on every link to them] → The warning is true on that computer: Logseq shows a broken image there too. See the open question about DVC.
- [The server's own watcher follows `assets/` only when the folder exists as the server starts] → A garden gets the folder with its first asset. Until the next start, the warning on a link goes away with the next edit of any open document. The command line reference says so.
- [On macOS the server's own watcher compares modification times every two seconds, now also for every file in `assets/`] → Neovim watches the files itself on macOS, so the server's watcher runs only for editors that cannot.
- [Each computation of an open document's diagnostics asks the file system once per asset link] → Measured below.

## Resolved Questions

### 1 - Does a link in a page property count?

Yes. `cover:: ![c](../assets/cover.png)` is read as a link like one in a block.

### 2 - How many warnings does the encode garden get, and are they right?

With a release build on the encode garden's 10,726 pages and journals, 1,712 documents hold 2,390 asset links. Opening all of them gave 28 warnings in 9 documents, and each of the 28 files is absent from `assets/`.

### 3 - How long does an edit take with many asset links open?

With the 20 documents that hold the most asset links open, 210 links together, 300 edits of another open page took 1.5 ms at the median and 2.0 ms at the 95th percentile from the `didChange` to the answer of the next request. The epic's target is 100 ms.

### 4 - Does codekiln's Neovim need a change?

No. In headless Neovim with codekiln's LazyVim configuration, a page with two links to missing files showed two warnings from `lsg`, writing one of the files took its warning away 101 ms later, and deleting the file brought the warning back.

## Open Questions

### 1 - Should a `.dvc` file beside a missing asset count as the asset being there?

The encode garden tracks large files with DVC, which leaves `photo.png.dvc` in git and the file itself in remote storage until it is fetched. On this Mac every such file is present, so the measurement shows no case. A garden cloned without its DVC files would warn on each of those links. The server could treat `<file>.dvc` as proof that the asset exists.
