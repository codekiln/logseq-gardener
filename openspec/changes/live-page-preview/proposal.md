## Why

codekiln wants to see the page they are editing as the published site shows it, from the current worktree, as fast as possible ([Epic #1319 · Live preview of the current page in a browser](https://github.com/codekiln/logseq-gardener/issues/1319)). Today the only way is `lsg publish`, which renders every page: a full build of the encode garden took about 20 seconds on an Apple M2 Pro ([docs/parity/publication-speed.json](https://github.com/codekiln/logseq-gardener/blob/main/docs/parity/publication-speed.json)), most of it rendering and writing pages nobody asked for. Reading, parsing and indexing the garden took about 3.4 of those seconds; rendering one page takes milliseconds. So a preview server that keeps the indexed garden in memory and renders a page only when the browser asks for it gives the published look at the cost of one index build. The design weighs WebAssembly and a shared server per garden, and starts native, with one server per editor.

## What Changes

- Add `lsg preview`, a local web server for one garden. It reads and indexes the garden once, renders a page with the publisher's own code when the browser asks for it, keeps the rendered page until a file in the garden changes, and reads the garden again after a change.
- `GET /_lsg/open?file=FILE` on the server leads to that file's page, so an editor can open the page before the garden is ready, and each page reloads itself after a change.
- The preview shows every page, also one that publishing would withhold, since only the person who runs it sees it.
- Split the publisher so `lsg publish` and `lsg preview` share the code that prepares the garden and renders one page; the files `lsg publish` writes are unchanged.
- Add `:Lsg preview` and the buffer-local key `<localleader>v` (view) to the Neovim plugin. They start one `lsg preview` per Neovim and garden, and open the current page in the browser.

## Capabilities

### New Capabilities

- `live-page-preview`: the `lsg preview` server: what it serves, how fast a page comes back, how it follows changes on disk, and how it shows a page that publishing would withhold.

### Modified Capabilities

- `neovim-plugin`: `:Lsg` gains `preview`, and the default keys gain `<localleader>v`.

## Impact

- `crates/logseq-gardener-sdk/src/site/`: the publisher is split into preparation and per-page rendering, and gains a preview entry point.
- `crates/logseq-gardener-sdk/src/publication.rs`: selection can treat every page as public.
- `src/`: a new `preview` command with a small HTTP server on `127.0.0.1` built on the standard library, and file watching with `notify`, which `lsg lsp` already uses.
- `lua/lsg/`: a preview module, a subcommand and a key.
- Docs: a how-to page in `logseq-gardener-docs` and the CLI help.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
