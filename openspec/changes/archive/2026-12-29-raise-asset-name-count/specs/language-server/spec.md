## MODIFIED Requirements

### Requirement: Copy a file into assets/ as Logseq does

The `initialize` response SHALL list `lsg.addAsset` in `executeCommandProvider.commands`. For `workspace/executeCommand` with that command and an argument object holding `textDocument`, the URI of a file of the garden, and `source`, the absolute path of a file anywhere on disk, the server SHALL copy the file into the garden's `assets/` folder, creating the folder when it is missing, as Logseq 0.10.15's `save-assets!` copies a file that `/Upload an asset`, a drop or a paste adds ([editor.cljs#L1405-L1419](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1405-L1419), [`upload-asset`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1530-L1559)). It SHALL answer with `path`, `uri` and `link` as `lsg.assetLink` answers for the source's file name, so the copy has the name Logseq gives it, `<stem>_<ms>_0<extension>`, and the link is `![name](path)` for an image, audio, video or PDF file and `[name](path)` for any other file ([assets.cljs#L117-L128](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/assets.cljs#L117-L128)).

The server SHALL answer with an error, and copy nothing, when `source` is missing, is not a string, is not an absolute path, or names something other than a readable regular file, or when the URI is outside the garden. A failed copy SHALL leave no partial file.

When a file in `assets/` already has the copy's name, as when the same file is added twice in one millisecond, the server SHALL raise the count at the end of the name, from `_0` to `_1` and on, and copy the file to the first name no file has. Logseq 0.10.15 writes over a file with the same name ([editor.cljs#L1405-L1451](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1405-L1451)); the server SHALL keep the earlier file instead. The server SHALL create each name only when no file has it, so two copies at the same moment never write the same file.

The command creates no page: it adds a file to `assets/`, and Logseq reads no page from that folder. The link it answers names no page either, so the page cases of the Logseq parity rule do not apply.

#### Scenario: A PDF added to a journal

- **WHEN** a client runs `lsg.addAsset` with `{"textDocument": {"uri": <journals/2026_01_02.md>}, "source": "/elsewhere/report.pdf"}` in a copy of the LSP fixture garden, which has no `assets/` folder, at a time `<ms>` milliseconds since the Unix epoch
- **THEN** `assets/report_<ms>_0.pdf` holds the bytes of `/elsewhere/report.pdf`, the source is unchanged, and the answer holds that path, its URI and `link` `![report.pdf](../assets/report_<ms>_0.pdf)`

#### Scenario: A document that Logseq links without embedding

- **WHEN** a client runs `lsg.addAsset` from `pages/Recipes.md` with `source` naming `/elsewhere/My budget.xlsx`
- **THEN** `assets/My_budget_<ms>_0.xlsx` holds the file and `link` is `[My budget.xlsx](../assets/My_budget_<ms>_0.xlsx)`, with no `!`

#### Scenario: A source that is not a file

- **WHEN** a client runs `lsg.addAsset` with a `source` that does not exist, or that names a folder, or with a relative `source`, or from a document outside the garden
- **THEN** the server answers with an error and the garden has no new file

#### Scenario: The same file added twice in one millisecond

- **WHEN** a client adds `/elsewhere/My photo.png` to `assets/` three times at the same time `<ms>`
- **THEN** the copies are `assets/My_photo_<ms>_0.png`, `assets/My_photo_<ms>_1.png` and `assets/My_photo_<ms>_2.png`, each holds the bytes of the source, and no call answers with an error
