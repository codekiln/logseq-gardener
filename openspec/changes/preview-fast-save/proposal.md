## Why

`lsg preview` prepares the whole garden again after every save before the browser sees the change. On a copy of logseq-encode-garden, which has about 11,500 pages, a preparation takes about 5 seconds, and the macOS file watcher and the page's once-a-second check add up to 2 more. [Issue #1444 · Preview: prepare only the files that changed, so a save reloads the page in milliseconds](https://github.com/codekiln/logseq-gardener/issues/1444) asks for a save to reach the open page well under a second after the file is written, while the page stays equal to the page `lsg publish` writes.

The SDK can now render one page of a prepared site from new text in about a millisecond, through `PreviewSite::render_text`, which [Issue #1904 · Render one page from the index's current text without preparing the whole site](https://github.com/codekiln/logseq-gardener/issues/1904) added for the live view and for this issue.

## What Changes

- After a save, the preview renders each changed page from its new text against the site it already prepared, and serves that page at once. It then prepares the garden again in the background, as it does today, so other pages that the change touches, such as the pages a new link points to, catch up.
- The preview keeps serving the old preparation while the new one runs, so a second save during a preparation is also fast.
- A page reloads only when its own bytes change. The reload script waits on `/_lsg/revision?route=ROUTE&seen=TAG`, which answers as soon as the page's bytes differ from the tag the page was served with, so the browser reloads within milliseconds instead of within a second, and does not reload a second time when the background preparation produces the same page.
- `lsg preview` reads file paths from its standard input, one per line, and treats each as a saved file, rendered at once. Neovim's `:Lsg preview` writes each saved buffer's path there, so a save from Neovim does not wait for the polling watcher, which compares modification times once a second on macOS.
- When `render_text` cannot render a change alone, such as a new page title or a page that shows a query, the page waits for the background preparation, as every change does today.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-page-preview`: the requirement `Follow changes on disk` gains the fast render of a changed page, the background preparation, the per-page reload and paths on standard input; the requirement `Open the current page from Neovim` gains the paths Neovim writes on save.

## Impact

- `src/preview.rs`: preparations run on their own threads; the main thread routes requests to the newest finished preparation and renders changed pages through `render_text`.
- `lua/lsg/preview.lua`: starts the server with a standard-input pipe and writes the path of each buffer written under the server's garden.
- `tests/preview.rs` and `tests/nvim/`: tests for the fast path, the per-page reload and the path Neovim sends.
- Documentation: `lsg/How-To/Preview-a-Page-in-a-Browser` and the preview's help text.
- No change to the SDK or to which pages `lsg` publishes.
