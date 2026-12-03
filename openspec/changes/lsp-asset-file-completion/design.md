## Context

`completion_context` reads the cursor's line as text and reports a page link, a tag, a block reference, a property key or a property value. `GardenIndex::completions_in` ranks the candidates for that context, and the server turns each candidate into a completion item whose text edit replaces the typed text and a closing pair after the cursor.

The index holds Markdown files beneath `pages/` and `journals/`. It reads no file beneath `assets/`. Since [PR #714 — warn about a link to an asset file that does not exist](https://github.com/codekiln/logseq-gardener/pull/714) it records each link to an asset file and asks the file system whether the file exists.

These facts shape the design:

- Logseq reads a link destination as a local asset when it holds no `://` and matches `^[./]*assets`: [`local-relative-asset?` in `deps/common/src/logseq/common/config.cljs`](https://github.com/logseq/logseq/blob/master/deps/common/src/logseq/common/config.cljs).
- Logseq decodes percent escapes in the destination before it reads the file: [`resolve-asset-real-path-url` in `src/main/frontend/handler/assets.cljs`](https://github.com/logseq/logseq/blob/master/src/main/frontend/handler/assets.cljs). The encode garden writes a space in an asset's name as `%20`.
- The encode garden keeps DVC-tracked files beneath `assets/.remote/<mount>/`, and DVC writes `<file>.dvc` beside each file it tracks.

## Goals / Non-Goals

**Goals:**

- Offer the files beneath `assets/` while a link or an image to one is typed, and narrow the list with each letter.
- Write the chosen file as a destination Logseq reads, and close the link.

**Non-Goals:**

- Complete the folder itself: `](../ass` offers nothing until `assets/` is typed.
- Copy a file into `assets/`, as Logseq's upload command does.
- Complete a destination outside `assets/`, such as a relative link to another Markdown file.

## Decisions

### An asset destination is read from the line, as the other contexts are

The text between the last `](` before the cursor and the cursor is the destination typed so far. It is an asset destination when it holds no white space, no `)` and no `://`, and starts with any run of `.` and `/` followed by `assets/`. That is the test `asset_file` applies to a finished link, so every destination that gets a `missing-asset` warning also gets completion. The typed text is what follows `assets/`.

An asset destination wins over the other kinds. Its test is narrow, and a destination sits inside a property value when a page property holds an image, such as `cover:: ![c](../assets/`.

The replaced range runs to the end of the destination and over a `)` that follows directly, and the candidate inserts its own `)`. This matches a page link, which replaces and inserts `]]`, so a line that a pairing plugin already closed ends with one `)`.

### The server reads the folder for each request

`GardenIndex::asset_files` walks `assets/` each time it is asked. The alternative is a list in the index that the watcher keeps current. The change that added the `missing-asset` warning declined that list because a client that watches no files would leave it stale, and the same holds here. The walk takes under 10 ms on the encode garden, measured below, and a file that was written a moment ago is offered.

The walk follows symlinks, because a garden can mount shared storage beneath `assets/` through one. It remembers each folder's real path, so a symlink that leads back to a folder already read ends there.

### Hidden files and DVC files are left out

A file whose name starts with a dot, such as `.gitignore` or `.DS_Store`, and a file whose name ends in `.dvc` are left out of the list. A page links the asset, and the `.dvc` file beside it would double every DVC-tracked entry. A folder whose name starts with a dot is read, because the encode garden's mounted files live beneath `assets/.remote/`.

### A name is written with percent escapes

The inserted text writes each white space character, `(`, `)` and `%` as a percent escape. White space and `)` would end the destination, an unmatched `(` breaks it in other Markdown readers, and a literal `%` followed by two hex digits would be decoded as another character. Every other character is written as it is, as Logseq writes an uploaded file's name. `asset_file` decodes the inserted text to the file's path, which a unit test checks.

### Ranking follows page names

A path equal to the typed text comes first, then the paths that start with it, then the other fuzzy matches by the score the published search uses, each without regard to letter case. Percent escapes in the typed text are decoded first, so `paper%20o` matches `paper one.pdf`. The `filterText` is the path with its escapes, which is what the typed characters spell.

### `/` becomes a trigger character

The list should open when `](../assets/` is complete, and `/` is its last character. An editor then also asks after every other `/`. Outside an asset destination the server answers from the text of the cursor's line: an empty list in prose, and page names after `[[Fruit/` as before.

## Risks / Trade-offs

- [A garden with tens of thousands of asset files makes each request slower, since the folder is read for every typed letter] → The encode garden's 1,231 offered files in 47 folders take under 10 ms. A list kept in the index is the remedy if a garden needs it.
- [A destination that Logseq does not treat as a link, such as text in a code span, still opens the list] → The other completion contexts read the line the same way, and the list appears only on request or after a trigger character.
- [The first item for empty typed text is whatever sorts first, here a file beneath `.remote/`] → Typing narrows the list, and a client sorts the 100 items it holds by its own match score.

## Resolved Questions

### 1 - How long does a request take on the encode garden?

With a release build on the encode garden, whose `assets/` holds 1,231 offered files in 47 folders, 100 requests for each typed text took, from the request to its answer:

| Typed text | Items | Median | 95th percentile |
| --- | --- | --- | --- |
| `](../assets/` | 100, incomplete | 7.3 ms | 8.5 ms |
| `](../assets/ima` | 100, incomplete | 8.1 ms | 10.4 ms |
| `](../assets/image_17574` | 10 | 7.5 ms | 8.7 ms |
| `](../assets/person` before `)` | 100, incomplete | 7.8 ms | 9.6 ms |
| `](../assets/Day%204` | 48 | 7.7 ms | 8.9 ms |
| `a/` in prose | 0 | 0.0 ms | 0.1 ms |

The epic's target is 100 ms at the 95th percentile.

### 2 - Does a link in a page property complete?

Yes. `cover:: ![c](/assets/ph` offers `photo.png`, and the asset destination wins over the property value.

### 3 - Does codekiln's Neovim need a change?

No. In headless Neovim with codekiln's LazyVim configuration on a copy of the fixture garden, typing `- ![img](../assets/` opened the `blink.cmp` menu with the server's three files, `Pap` narrowed it to `Papers/paper one.pdf`, and accepting that item left `- ![img](../assets/Papers/paper%20one.pdf)` with no warning on the line.

`blink.cmp`'s own Path source lists the same folder beside the server's items, because `../assets/` is also a path from the page's folder. Its items show one folder level at a time and insert the name as it is on disk, without `%20` and without the closing `)`. The two sources are told apart by the `detail` `asset file`.

## Open Questions

### 1 - Should the list also leave out the files a `.gitignore` in `assets/` names?

The encode garden's `.gitignore` files beneath `assets/` name the DVC-tracked files themselves, which pages do link, so the list keeps them. A garden could use a `.gitignore` there for files it never links, such as exports in progress.
