## Context

[Epic #1319 · Live preview of the current page in a browser](https://github.com/codekiln/logseq-gardener/issues/1319) asks for a preview like LazyVim's Markdown preview (`<leader>cp`) that looks like the published site, reads the current worktree, follows changes made by any process, and renders a page when it is asked for. This change opens the current page from LazyVim; later issues under the epic follow links and share one server.

What `lsg` already has:

- **The publisher** (`site::publish_site_with_options`) is one function that reads the garden, selects pages, builds the name, reference, query and hierarchy indexes, then renders every page, list, graph and search file and writes them. Rendering one selected page uses only the indexes and the page's document.
- **The site's fixed files** (shell, outline, sidebar, query and reference scripts and styles) are computed from constants and two settings, readable URLs and page properties.
- **`lsg lsp`'s in-memory index** (`sdk::index`) updates one file at a time as files change, but it is a different index: it answers editor requests and has none of the publisher's selection, routes or rendering state.

Most of a publish goes to work a preview does not need. On the encode garden, `lsg publish` spends about 3.4 s reading, parsing and indexing the garden and about 16 s rendering, compressing and writing every page, search file and graph, while rendering one page takes under a millisecond ([docs/parity/publication-speed.json](https://github.com/codekiln/logseq-gardener/blob/main/docs/parity/publication-speed.json), measured on an Apple M2 Pro). A server that prepares the garden once and renders a page when the browser asks for it pays the 3.4 s once.

## Goals / Non-Goals

**Goals:**

- Show the current page as `lsg publish --readable-urls --journals` would publish it, from the files on disk.
- Show the first page after one preparation of the garden, and every later page in milliseconds.
- Show a change made on disk by any process after the garden is prepared again, and reload the open page then.
- Start from LazyVim with one key.

**Non-Goals:**

- Following a link to a namespace page, a page with no file, All pages, the journals feed or the graph view: [Issue #1330 · Preview: follow a link from the previewed page to any page](https://github.com/codekiln/logseq-gardener/issues/1330).
- Sharing one server between Neovim sessions on the same garden: [Issue #1331 · Preview: share one lsg preview server per garden between Neovim sessions](https://github.com/codekiln/logseq-gardener/issues/1331).
- Preparing only what a change touches, so a save costs milliseconds instead of a full preparation: [Issue #1444 · Preview: prepare only the files that changed, so a save reloads the page in milliseconds](https://github.com/codekiln/logseq-gardener/issues/1444).

## Decisions

### `lsg preview` renders each page with the code `lsg publish` uses

`lsg preview` and `lsg publish` now run the same code to prepare the garden and to render a page, so a page in the preview is the page `lsg publish` writes, apart from the reload script the preview adds. After `build_site` prepares the garden, it either writes every page, for `lsg publish`, or passes a `PreviewSite` to the preview's request loop, which renders a page when the browser asks for it and returns when a file changes. The publisher's indexes borrow from one another and from the loaded garden, so Rust cannot keep them in a struct; running the request loop inside `build_site` keeps them alive without one.

Rejected: run `lsg publish` into a temporary folder on each change (20 s per change on the encode garden); restrict the publisher to one route per request (3.4 s per page, every page); build the preview on `lsg lsp`'s index (it has none of the publisher's state, so the page would look different from the site).

### Cache rendered pages until the garden changes

Each rendered page, and each file it needs (its `_refs/` fragments, query results and copied assets), is kept in memory under its route. A later request for the route is answered from memory. Any change in the garden drops the cache and prepares the garden again, because one changed page can change the references, queries and hierarchy on any other page.

Each change prepares the whole garden again, which is the slow part of this design: on the encode garden a save takes about three seconds to reach the browser. Preparing only the changed file needs the publisher's indexes to update one file at a time, as `lsg lsp`'s index already does; [Issue #1444 · Preview: prepare only the files that changed, so a save reloads the page in milliseconds](https://github.com/codekiln/logseq-gardener/issues/1444) tracks that work.

### Each Neovim starts its own `lsg preview` for a garden

`lsg preview --graph ROOT` serves one garden on `127.0.0.1` at a free port and prints its address on the first line of stdout once it listens, before the garden is prepared. The editor opens `/_lsg/open?file=FILE`, which the server answers with a redirect to the page's route once the garden is ready, so the browser opens at once and the editor needs no route of its own. A small script in each page asks `/_lsg/revision` every second and reloads the page after a new preparation. Neovim starts one server for each garden the person previews and stops it when Neovim exits, so two Neovims on the same garden run two servers. [Issue #1331 · Preview: share one lsg preview server per garden between Neovim sessions](https://github.com/codekiln/logseq-gardener/issues/1331) makes a second Neovim find and use the server the first one started, by writing the server's address to a file under the garden's cache folder. The server already serves every page of its garden, so that change adds the address file and decides when the shared server stops.

### Watch files with notify, as `lsg lsp` does

The server watches the garden with the `notify` crate, which `lsg lsp` already uses with the same macOS backend, so a change from the editor, git, the Logseq app or another agent is seen. It waits until no event arrives for 150 ms, so a save that writes several files prepares the garden once. Events under `.git/`, `logseq/bak/` and hidden folders are ignored.

### Start native; keep WebAssembly for in-browser editing

`lsg preview` runs as a native program on the person's computer. It reads the garden's files where they are, reads each page's dates from git and prepares the garden on several threads, with the publisher's code unchanged. Compiled to WebAssembly, the same code would run inside the browser instead. The browser would need every file of the garden copied into the page, would run the code on one thread unless the server sent extra security headers, and the SDK's code that reads files and runs `git` would first have to be split out. WebAssembly pays off when the browser re-renders a page while the person types, which is the web editor of [Epic #1306 · grow lsg into a live LazyVim and web editor](https://github.com/codekiln/logseq-gardener/issues/1306). A preview of files on disk gains nothing from it, so this change uses the native program.

### `<localleader>v` and `:Lsg preview` in LazyVim

LazyVim's `lang.markdown` extra maps `<leader>cp` to markdown-preview.nvim in Markdown buffers, and `lsg`'s keys must clash with no LazyVim key. Following [Issue #1301 · Add a rule for turning a Logseq feature into idiomatic LazyVim](https://github.com/codekiln/logseq-gardener/issues/1301), a feature with no Logseq shortcut gets a buffer-local `<localleader>` key with a mnemonic and a `:Lsg` subcommand. `<localleader>p` already opens a page, so the preview takes `<localleader>v`, v for view. The plugin opens the address with `vim.ui.open`, as LazyVim does for links.

### Show every page, as if each were public

The preview chooses pages as `lsg publish --include-all --journals --readable-urls` does with the garden's `logseq/config.edn`, and then shows every one of them, including a page marked `public:: false`. Only the person who runs the preview can see it, and in a private garden, which leaves `:publishing/all-pages-public?` unset, publishing's rules would show no page at all. `SiteOptions::every_page` turns this on for the preview, and `lsg publish` keeps withholding those pages.

When two files have the same page title, such as two `README.md` files outside `pages/` in the encode garden, `lsg publish` stops with an error, because both pages would publish to the same URL. `lsg preview` instead leaves out every page with that title and the pages under it, prints the title on stderr, prepares the garden again and serves every other page.

### The first page appears in under four seconds on the encode garden, and later pages in milliseconds

On the encode garden (11,210 pages, this Linux workstation, release build, 2026-12-20): the first page took 3.6 s from the request, of which preparation took 3.2 s (read 84 ms, parse 475 ms, index 2,503 ms, render setup 209 ms) and the first attempt that found the two `README` files about 0.4 s. Another page then took 6.7 ms, and the same page again 0.2 ms. On the docs garden (129 pages) preparation took 113 ms and a page about 1 ms. Indexing takes most of the time, so preparing only the changed files, [Issue #1444 · Preview: prepare only the files that changed, so a save reloads the page in milliseconds](https://github.com/codekiln/logseq-gardener/issues/1444), is the next speed-up.

## Risks / Trade-offs

- [A change re-reads the whole garden, about 3.2 s on the encode garden] → pages already sent keep being served until the new preparation finishes, and the time is reported on stderr by phase, so the cost is visible and the incremental step has a number to beat.
- [Any program on this computer that finds the port can read every page, including pages marked `public:: false`; on a computer shared with other accounts, those accounts can too] → the server listens only on `127.0.0.1`, at a port the operating system picks. A later change can require a random token in the address the editor opens.
- [Splitting the publisher could change published output] → the publish tests and the docs-site build check that the published files are unchanged.
- [The server holds the garden in memory, about 1 GB for the encode garden at peak publish] → one server per Neovim for now; [Issue #1331 · Preview: share one lsg preview server per garden between Neovim sessions](https://github.com/codekiln/logseq-gardener/issues/1331) shares one server per garden.
