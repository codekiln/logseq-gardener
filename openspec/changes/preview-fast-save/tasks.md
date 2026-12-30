## 1. Server

- [x] 1.1 Send the changed paths from the watcher, relative to the garden root, and read paths from standard input on a thread of their own
- [x] 1.2 Run each preparation on its own thread that answers forwarded requests until it is retired, and route requests from the main thread to the newest finished preparation
- [x] 1.3 After the quiet period, render each changed page with `render_text` against the newest preparation, serve the rendered pages, and start a background preparation, at most one at a time
- [x] 1.4 Tag each served HTML page, answer `/_lsg/revision?route=ROUTE&seen=TAG` when the tag differs or after 25 seconds, and make the reload script wait on it
- [x] 1.5 Print on stderr when a page is rendered from its new text, and why when it is not

## 2. Neovim

- [x] 2.1 Start `lsg preview` with a standard-input pipe and write the path of each buffer written inside the server's graph root

## 3. Tests

- [x] 3.1 `tests/preview.rs`: a change the prepared site renders alone, the page after the background preparation equals the published page with the same tag, the reload request answers a changed page, another page's change leaves the tag alone, a path on standard input
- [x] 3.2 `tests/nvim/`: writing a previewed page sends its path to the server's standard input

## 4. Documentation and timing

- [x] 4.1 Update `lsg/How-To/Preview-a-Page-in-a-Browser` and the preview's help text
- [x] 4.2 Time a save on a copy of logseq-encode-garden and record it on the issue's pull request and in the docs journal
