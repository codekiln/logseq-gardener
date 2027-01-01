## 1. Neovim to the view

- [x] 1.1 Add `lsg.liveZoom` to `lsg lsp`: hear it from the leader only, send `ToSite::Zoom`, and offer it in the server's commands
- [x] 1.2 Remember each page's zoom line in the site thread, send `{"zoom": …}` after the redraw and on subscribe, and forget the lines when following goes off
- [x] 1.3 In the plugin, send the current window's zoom on a cursor move, window and buffer entry, and after `:Lsg zoom`, only when it changed
- [x] 1.4 In `live.js`, zoom on a `zoom` update, and wait while the editor is open

## 2. The view to Neovim

- [x] 2.1 Post a visit with `zoom` true from the zoom keys, bullet, breadcrumb, Back and Forward, and the zoom out the editor makes
- [x] 2.2 Read the visit's `zoom` flag in `lsg lsp` and send `lsg/zoom` instead of `window/showDocument`
- [x] 2.3 Answer `lsg/zoom` in the plugin: pick the window, zoom to the line or the page, keep the cursor in the zoom, and count the zoom as sent

## 3. Tests

- [x] 3.1 A Neovim test for `lsg.liveZoom` and the `lsg/zoom` answer
- [x] 3.2 Extend the live zoom browser test for both directions
- [x] 3.3 Rust tests for the visit's zoom flag

## 4. Docs

- [x] 4.1 Update the live view How-To and the Outline editing audit row
- [x] 4.2 Journal entry file and the Changelog bullet

## 5. Found while building

- [x] 5.1 Keep the page's own path in a zoom's address: `#live-zoom/…` resolved against the page's `<base>`, so a zoom moved the address to the home page's path
