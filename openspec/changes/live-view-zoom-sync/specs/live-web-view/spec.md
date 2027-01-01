## ADDED Requirements

### Requirement: Keep the live view and Neovim zoomed into the same block

While following is on, the live view and the editor that last sent `lsg.liveView` SHALL show the same zoom of the page the view shows, whichever of them zooms.

- The Neovim plugin SHALL send `lsg.liveZoom` with the buffer's URI and the first line, counted from 1, of the block the current window zooms into, or `null` when the window shows the whole page, when that differs from what it last sent for the buffer: after `:Lsg zoom`, a cursor move, and on entering a window or a buffer. It SHALL send nothing while following is off, before it opened the view, or in a buffer with no `lsg lsp`.
- `lsg lsp` SHALL hear `lsg.liveZoom` only from the editor that leads the view. It SHALL send each browser on the page `{"zoom": line}` or `{"zoom": null}` after the page's redraw, and a browser that loads the page later the last line it heard, marked `remembered`. Turning following off SHALL forget the lines.
- On `{"zoom": line}`, the browser SHALL zoom into the block of the page's own outline whose `data-lsg-line` is that line, and on `{"zoom": null}` SHALL show the whole page, with one history entry; a zoom to the block already zoomed SHALL change nothing. While the block editor is open, the browser SHALL zoom when it closes. A page that opened at a zoom's address SHALL keep that zoom over a `remembered` one.
- When the person zooms in the browser, by key, bullet, breadcrumb link, Back or Forward, or the view zooms out because the editor opened outside the zoom, the browser SHALL post a visit with `zoom` true, the page's route, the zoomed block's `data-lsg-line` as `line` and the version it shows, or no `line` for the whole page. A zoom that only follows its block through a redraw, a zoom Neovim asked for, and a page that opens at a zoom's address SHALL post nothing.
- On a visit with `zoom` true, under the same conditions as the requirement `Move Neovim's cursor to the clicked block`, `lsg lsp` SHALL send the leading editor the request `lsg/zoom` with the page's URI and the `line`, or no `line`, instead of `window/showDocument`. When a visit names a line that `lsg lsp` can't read from the leading editor's text, it SHALL send nothing.
- The plugin SHALL answer `lsg/zoom` by zooming to the block on that line, or out to the whole page, the current window when it shows the page, else the first window of the current tab page that shows it, else the current window after opening the page in it. The cursor SHALL stay where it is when the zoom shows it, and otherwise move to the zoomed block's first line. The plugin SHALL NOT send that zoom back with `lsg.liveZoom`.

Logseq 0.10.15 has one window and one zoom, so it has no rule for two views; this follows [Issue #2391](https://github.com/codekiln/logseq-gardener/issues/2391). Zooming decides no page `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: A zoom in Neovim zooms the browser

- **WHEN** the view shows `pages/Outline.md`, whose block `b` starts on line 2, and the person runs `:Lsg zoom` on `b` in Neovim
- **THEN** the plugin sends `lsg.liveZoom` with the page's URI and 2, and the browser shows only `b` and its children

#### Scenario: Zooming out in Neovim zooms the browser out

- **WHEN** the window is zoomed into the top-level block `a` and the person runs `:Lsg zoom out`
- **THEN** the plugin sends `lsg.liveZoom` with `null`, and the browser shows the whole page

#### Scenario: Entering a window that isn't zoomed

- **WHEN** one window is zoomed into `b`, and the person moves to another window on the same page that isn't zoomed
- **THEN** the plugin sends `lsg.liveZoom` with `null`, and the browser shows the whole page

#### Scenario: A zoom in the browser zooms Neovim

- **WHEN** the person clicks the bullet of `b` on line 2 in the browser, while the leading Neovim's buffer holds the text the browser shows
- **THEN** the browser posts a visit with `zoom` true and `line` 2, `lsg lsp` sends that Neovim `lsg/zoom` with the page's URI and line 2, and the window that shows the page zooms into `b` without sending the zoom back

#### Scenario: The browser zooms out to the page

- **WHEN** the browser is zoomed into `a`, a top-level block, and the person presses `Mod+,` in its editor
- **THEN** the browser posts a visit with `zoom` true and no `line`, and `lsg lsp` sends `lsg/zoom` with no `line`

#### Scenario: A page opened at a zoom's address keeps it

- **WHEN** Neovim's window last showed the whole page, and the person opens the page at `#zoom/2`
- **THEN** the view stays zoomed into the block at `2`

#### Scenario: The page changed since the browser drew it

- **WHEN** the browser posts a zoom visit with a version older than the page's latest
- **THEN** `lsg lsp` sends no `lsg/zoom`

#### Scenario: Following is off

- **WHEN** following is off and the person zooms in either Neovim or the browser
- **THEN** the other side doesn't zoom
