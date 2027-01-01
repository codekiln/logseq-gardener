## ADDED Requirements

### Requirement: Paste or drop a file in the block editor

When the person pastes in the block editor and the clipboard holds files but no plain text and no HTML, or drops files on the block editor, the live view SHALL save each file in the garden's `assets/` folder and write its link at the caret, as Logseq 0.10.15's `editor-on-paste!` and `upload-asset` do ([`paste.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L219-L259), [`upload-asset`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1530-L1559)). A paste whose clipboard holds text SHALL keep the editor's text paste, as Logseq's does unless its `:editor/preferred-pasting-file?` setting is on.

The browser SHALL send each file's bytes in its own request to `POST /_lsg/live/asset`, with the page's path and the file's name in the query and the token in the request header that edits use. The view SHALL name the copy as `lsg.addAsset` names it, `<stem>_<milliseconds>_<count><extension>`, raising the count past a name already taken, SHALL write it without replacing any file, and SHALL answer with the copy's path and the link `lsg.addAsset` gives: `![name](../assets/…)` for an image, audio, video or PDF file and `[name](../assets/…)` for any other file, relative to the page's folder. A request without the token, with a page path that is absolute or holds `..`, with no file name or one that holds `:`, or whose body ends before its `Content-Length`, SHALL copy nothing and leave no partial file.

The editor SHALL put each link at the caret as Logseq's `commands/insert!` does: one space between the link and the text before it, unless the link starts the text or a line, one space before the text after it, and the caret after the link. The link SHALL reach Neovim as the block's text when the person leaves the block, as typed text does.

#### Scenario: Paste a screenshot

- **WHEN** the person pastes a clipboard that holds only an image named `image.png` in the block editor of `journals/2026_12_31.md`, with the caret after `see`
- **THEN** `assets/` holds `image_<ms>_0.png` with the image's bytes, and the editor's text reads `see ![image.png](../assets/image_<ms>_0.png)` with the caret after the link

#### Scenario: Drop a PDF

- **WHEN** the person drops `report.pdf` on the block editor of `pages/Fruit.md`
- **THEN** `assets/` holds `report_<ms>_0.pdf`, and the editor writes `![report.pdf](../assets/report_<ms>_0.pdf)` at the caret

#### Scenario: Drop a file Logseq links without embedding

- **WHEN** the person drops `notes.zip` on the block editor
- **THEN** the editor writes `[notes.zip](../assets/notes_<ms>_0.zip)` at the caret, without `!`

#### Scenario: Drop two files

- **WHEN** the person drops `a.png` and `b.png` on the block editor
- **THEN** both land in `assets/`, and the editor writes both links at the caret, one space apart

#### Scenario: A paste with text keeps the text

- **WHEN** the clipboard holds a file and its name as plain text
- **THEN** the editor pastes the text, and nothing is added to `assets/`

#### Scenario: A request without the token

- **WHEN** a request posts a file's bytes to `/_lsg/live/asset` without the token
- **THEN** the view answers `403`, and `assets/` holds no new file

#### Scenario: A page path outside the garden

- **WHEN** a request with the token names the page `../outside.md`
- **THEN** the view answers `400`, and `assets/` holds no new file

#### Scenario: A body cut short

- **WHEN** a request with the token ends its body before its `Content-Length`
- **THEN** `assets/` holds no new file
