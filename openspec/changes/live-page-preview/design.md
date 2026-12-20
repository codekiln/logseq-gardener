## Context

[Epic #1319 · live preview of the current page in a browser](https://github.com/codekiln/logseq-gardener/issues/1319) asks for a preview like LazyVim's Markdown preview (`<leader>cp`) that looks like the published site, reads the current worktree, follows changes made by any process, and renders a page when it is asked for. This change is milestone 1: open the current page from LazyVim.

What `lsg` already has:

- **The publisher** (`site::publish_site_with_options`) is one function that reads the garden, selects pages, builds the name, reference, query and hierarchy indexes, then renders every page, list, graph and search file and writes them. Rendering one selected page uses only the indexes and the page's document.
- **The site's fixed files** (shell, outline, sidebar, query and reference scripts and styles) are computed from constants and two settings, readable URLs and page properties.
- **`lsg lsp`'s in-memory index** (`sdk::index`) updates one file at a time as files change, but it is a different index: it answers editor requests and has none of the publisher's selection, routes or rendering state.

Measured cost, from `docs/parity/publication-speed.json` (encode garden, 9,725 source files, Apple M2 Pro): read 0.65 s, parse 0.46 s, index 2.25 s, render 6.5 s, search 2.0 s, graph 1.1 s, write 6.2 s. Preparing the garden is about 3.4 s; rendering one of 9,719 pages is under 1 ms on average.

## Goals / Non-Goals

**Goals:**

- Show the current page as `lsg publish --readable-urls --journals` would publish it, from the files on disk.
- Show the first page after one preparation of the garden, and every later page in milliseconds.
- Show a change made on disk by any process after the garden is prepared again, and reload the open page then.
- Start from LazyVim with one key.

**Non-Goals:**

- Follow every link on the page to a working page: namespace pages, pages with no file, All pages, the journals feed and the graph view are milestone 2 ([#1319](https://github.com/codekiln/logseq-gardener/issues/1319)).
- Share one server between Neovim sessions on the same garden: milestone 3.
- Prepare only what a change touches, so a change costs milliseconds instead of a full preparation.

## Decisions

### Split the publisher at the prepared garden, and render inside its scope

The publisher builds its indexes as local variables that borrow one another and the loaded garden. Holding them in a struct would make the struct borrow itself. Instead, preparation stays one function, and at the point where pages would be rendered it either renders every page (publish) or hands a `PreviewSite` to a callback (preview). The callback runs the server's request loop and returns when the garden changes; the caller then prepares again. The code that renders one selected page's body moves to a function both paths call, so a page in the preview is the page `lsg publish` writes, byte for byte, apart from scripts the preview adds.

Rejected: run `lsg publish` into a temporary folder on each change (20 s per change on the encode garden); restrict the publisher to one route per request (3.4 s per page, every page); build the preview on `lsg lsp`'s index (it has none of the publisher's state, so the page would look different from the site).

### Cache rendered pages until the garden changes

Each rendered page, and each file it needs (its `_refs/` fragments, query results and copied assets), is kept in memory under its route. A later request for the route is answered from memory. Any change in the garden drops the cache and prepares the garden again, because one changed page can change the references, queries and hierarchy on any other page. Preparing only what changed needs the publisher's indexes to update one file at a time, as `lsg lsp`'s index does; that is the later step this design leaves room for, since a request already asks for one route.

### One server per garden, started by the editor

`lsg preview --graph ROOT` serves one garden on `127.0.0.1` at a free port and prints its address on the first line of stdout once it listens, before the garden is prepared. The editor opens `/_lsg/open?file=FILE`, which the server answers with a redirect to the page's route once the garden is ready, so the browser opens at once and the editor needs no route of its own. A small script in each page asks `/_lsg/revision` every second and reloads the page after a new preparation. Milestone 1 starts one server per Neovim and garden and keeps it until Neovim exits. Milestone 3 records the address in a state file under the garden's root key so a second Neovim finds the running server; the server already serves any page of its garden, so that step adds discovery and a lifetime rule, not a new server.

### Watch files with notify, as `lsg lsp` does

The server watches the garden with the `notify` crate, which `lsg lsp` already uses with the same macOS backend, so a change from the editor, git, the Logseq app or another agent is seen. It waits until no event arrives for 150 ms, so a save that writes several files prepares the garden once. Events under `.git/`, `logseq/bak/` and hidden folders are ignored.

### Start native; keep WebAssembly for in-browser editing

Native Rust reads the files where they are, runs the git history and preparation on several threads, and reuses the publisher unchanged. WebAssembly would have to receive every file of the garden in the browser, gives up threads unless the page is cross-origin isolated, and needs the SDK's file and process access separated out first. Its gain is rendering in the browser while a person types, which belongs to the web editor of [#1306 · Epic: grow lsg into a live LazyVim and web editor](https://github.com/codekiln/logseq-gardener/issues/1306). A preview of files on disk gains nothing from it, so this change starts native.

### `<localleader>v` and `:Lsg preview` in LazyVim

LazyVim's `lang.markdown` extra maps `<leader>cp` to markdown-preview.nvim in Markdown buffers, and `lsg`'s keys must clash with no LazyVim key. Following the translation rule of [#1301](https://github.com/codekiln/logseq-gardener/issues/1301), a feature with no Logseq shortcut gets a buffer-local `<localleader>` key with a mnemonic and a `:Lsg` subcommand. `<localleader>p` already opens a page, so the preview takes `<localleader>v`, v for view. The plugin opens the address with `vim.ui.open`, as LazyVim does for links.

### Show every page, as if each were public

The preview selects pages as `lsg publish --include-all --journals --readable-urls` does with the garden's `logseq/config.edn`, but treats every page as public. A first version that withheld pages showed nothing at all in the plugin's own fixture garden, which, like a private garden, does not set `:publishing/all-pages-public? true`. Only the person who runs the preview sees it, and they asked for the page. `SiteOptions::every_page` carries the choice, so `lsg publish` is unchanged.

When two pages cannot share one site, such as two `README.md` files outside `pages/` in the encode garden, publishing fails. The preview instead leaves out the later title, says so on stderr, and prepares again, so one stray file does not hide the whole garden.

### Measured

On the encode garden (11,210 pages, this Linux workstation, release build, 2026-12-20): the first page took 3.6 s from the request, of which preparation took 3.2 s (read 84 ms, parse 475 ms, index 2,503 ms, render setup 209 ms) and the first attempt that found the two `README` files about 0.4 s. Another page then took 6.7 ms, and the same page again 0.2 ms. On the docs garden (129 pages) preparation took 113 ms and a page about 1 ms. Indexing dominates, so the next speed-up is the incremental preparation this design leaves room for.

## Risks / Trade-offs

- [A change re-reads the whole garden, about 3.2 s on the encode garden] → pages already sent keep being served until the new preparation finishes, and the time is reported on stderr by phase, so the cost is visible and the incremental step has a number to beat.
- [The server answers anyone on this computer who finds its port] → it listens only on `127.0.0.1`; the pages are the person's own garden, which their account can read anyway.
- [Splitting the publisher could change published output] → the publish tests and the docs-site build check that the published files are unchanged.
- [The server holds the garden in memory, about 1 GB for the encode garden at peak publish] → one server per Neovim for now; milestone 3 shares it.
