## ADDED Requirements

### Requirement: Name a pasted file and its link as Logseq does

The `initialize` response SHALL list `lsg.assetLink` in `executeCommandProvider.commands`. For `workspace/executeCommand` with that command and an argument object holding `textDocument` with the URI of a file of the garden and `fileName`, the name of the file being pasted, the server SHALL answer with:

- `path`: `assets/<name>` relative to the garden root, where `<name>` is the name Logseq 0.10.15's `save-assets!` gives the first file of a paste ([editor.cljs#L1405-L1419](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1405-L1419)): the file name's stem with each space, `%` and `/` replaced by `_`, then `_`, the current time in milliseconds since the Unix epoch and `_0`, with each run of `_` collapsed into one, then the extension;
- `uri`: the URI of that file;
- `link`: the link Logseq's `upload-asset` inserts ([editor.cljs#L1515-L1559](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1515-L1559), [assets.cljs#L117-L127](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/assets.cljs#L117-L127)): `[<fileName>](<path>)`, where `<path>` runs from the document's folder to the file and is not percent-encoded.

The link SHALL start with `!` when the file's extension, in any letter case, is `pdf` or one of Logseq 0.10.15's image, audio or video formats. Logseq's link test leaves out `mkv`, `wma` and `ogg`, so their links start without `!`.

The extension SHALL be the part of the name from its last `.` when that part is one of the formats Logseq lists in `extname-of-supported?` ([config.cljs#L112-L147](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/config.cljs#L112-L147), with the text formats of [graph_parser/config.cljs#L61-L64](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/config.cljs#L61-L64)), and otherwise the part from the first `.` after the name's first character. The server SHALL write no file and create no folder. It SHALL answer with an error when `fileName` is missing, empty or not a string, and when the URI is outside the garden.

The command creates no page: it names a file in `assets/`, and Logseq reads no page from that folder. The command always names a file in `assets/`, even when `:assets/alias-dirs` in `logseq/config.edn` sends that extension to another folder.

#### Scenario: A screenshot pasted into a journal

- **WHEN** a client runs `lsg.assetLink` with `{"textDocument": {"uri": <journals/2026_01_02.md>}, "fileName": "image.png"}` in the LSP fixture garden at a time `<ms>` milliseconds since the Unix epoch
- **THEN** the answer holds `path` `assets/image_<ms>_0.png`, the URI of that file, and `link` `![image.png](../assets/image_<ms>_0.png)`, and the garden has no new file

#### Scenario: A name with spaces and a non-image file

- **WHEN** a client runs `lsg.assetLink` from `pages/Recipes.md` with `fileName` `My  notes%2.txt`
- **THEN** `path` is `assets/My_notes_2_<ms>_0.txt` and `link` is `[My  notes%2.txt](../assets/My_notes_2_<ms>_0.txt)`, with no `!`

#### Scenario: A page in a subfolder of pages

- **WHEN** a client runs `lsg.assetLink` from `pages/archive/Old.md` with `fileName` `image.png`
- **THEN** `link` is `![image.png](../../assets/image_<ms>_0.png)`

#### Scenario: A missing file name

- **WHEN** a client runs `lsg.assetLink` with `{"textDocument": {"uri": <pages/Recipes.md>}, "fileName": ""}`
- **THEN** the server answers with an error
