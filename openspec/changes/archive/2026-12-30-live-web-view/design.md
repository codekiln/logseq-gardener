## Context

`lsg preview` serves a garden's pages from the files on disk. Its main thread prepares the garden with `preview_site`, which hands a `PreviewSite` to a closure, and answers requests from connection threads through a channel until a file changes; then it prepares the garden again, about 5 seconds on logseq-encode-garden. Neovim's `\v` starts one `lsg preview` per garden.

`lsg lsp` runs one main loop that waits with `crossbeam_channel::select!` on the client's messages and on the file watcher's events. It keeps each open buffer's text and version in `Server::buffers` and `Server::versions`, and it already edits buffers with `workspace/applyEdit` through `commands::send_edits`, which names the buffer's version.

The prototype of [Issue #1313](https://github.com/codekiln/logseq-gardener/issues/1313), written up on [lsg/Live-Web-View-Prototype](https://codekiln.github.io/logseq-gardener/lsg/Live-Web-View-Prototype/), found:

- A keystroke reached the browser in a median of 1.7 ms on a journal and 29 ms on the garden's largest page, where sending the whole page, about 700 KB, was the cost.
- Neovim answers `applied: true` to an edit that names an older version of the buffer, and then drops it.
- Neovim waits up to 150 ms (`debounce_text_changes`) before it sends a change.

[Issue #1904](https://github.com/codekiln/logseq-gardener/issues/1904) added `PreviewSite::render_text`, which renders one page from new text in 1 ms on a journal and 25 ms on the largest page, or answers `PrepareAgain` when the text changes something other pages depend on.

The rendered page's `<main>` holds the title, then `<ul class="outline">` with one `<li>` per top-level block, then the references sections. A preview page already marks some blocks with `<span id="source-block-N">`, where `N` is the block's byte offset in the source, for the blocks that search or linked references open.

The plan for site plugins in the live view, [`openspec/changes/live-plugin-host-api`](../live-plugin-host-api/design.md) for [Issue #1906](https://github.com/codekiln/logseq-gardener/issues/1906), names a block by its first line, counted from 1, in a page version, and settles an edit on Neovim's next change. This change serves both.

## Goals / Non-Goals

**Goals:**

- Show the page Neovim is editing in a browser, redrawn within a few milliseconds of each change Neovim sends on a journal, and within tens of milliseconds on the garden's largest page.
- Edit a block's text in the browser and have it reach the unsaved buffer, and tell the person when it did not.
- Never slow the language server: completion, hover and diagnostics answer while the view prepares or renders.
- Open the view the way a LazyVim user opens anything else in `lsg`: a `:Lsg` command and a key under `<localleader>`.

**Non-Goals:**

- Site plugins in the live view, `host.onPageChanged`, `host.block` and `host.edit`. [Issue #1906](https://github.com/codekiln/logseq-gardener/issues/1906) builds them on this view.
- Inserting, removing, moving or indenting blocks from the browser. Editing one block's text first shows how edits are confirmed; structure edits follow.
- Making the browser follow Neovim's cursor or current buffer. The person opens a page with `<localleader>V`; following the cursor is a separate feature.
- Lowering Neovim's `debounce_text_changes`. It also sets how often `lsg lsp` re-indexes a page; changing it is a separate decision with its own measurement.
- Showing an unsaved change that needs the garden prepared again before the person saves.

## Decisions

### Serve the view from `lsg lsp`, started on request

The view runs inside `lsg lsp`, because that process already holds every unsaved buffer and can edit it; a separate process would need its own channel to Neovim for both. It starts the first time Neovim sends `lsg.liveView`, not with the server, because preparing the garden takes seconds and memory that a person who never opens the view should not pay. One view serves every page of the garden, and it stops with the language server, as `lsg preview` stops with Neovim. This follows [My/Principle/Simplify/Minimize Surface Area](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Minimize%20Surface%20Area.md): no new process, port setting or lifetime to learn.

Alternative considered: extend `lsg preview` to receive buffer text from Neovim. Rejected: Neovim would have to send every change twice, and edits would need a path back into the buffer that the language server already has.

### Keep the main loop free with two threads and channels

The view has an HTTP thread that accepts connections, a thread per connection, and a site thread that owns the `preview_site` preparation and every render. The main loop sends the site thread a snapshot of each open buffer, its path, text and version, after each change, over an unbounded channel, so a send never blocks; the site thread redraws only the pages a browser shows. The site thread drains its channel before each render and renders only the newest text of each page. The main loop's `select!` gains the view's channel, for edits from the browser, and a deadline for the oldest pending edit, beside the file watcher's channel.

The site thread prepares the garden with the options `lsg preview` uses, so the view shows what `\v` shows. The code that both need, such as the options and the content types, moves into the SDK's `site` module, and `lsg preview` uses it from there, so the two views cannot drift apart ([My/Principle/Simplify/Create Uniform Interfaces](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Create%20Uniform%20Interfaces.md)).

### Send the deepest changed block, and the whole `<main>` when nothing smaller holds the change

For each render, the site thread reads `<main>` into a tree of blocks: each `<li>` of an outline keeps its own markup, with its child list's items as children, counting `<li` and `</li>` tags. The renderer escapes `<` in text and code, so the count is exact for the renderer's own markup. The thread compares the tree with the previous render and walks down while only one child differs. It sends a `replace` of that block, found by its path of child positions, or a `splice` of the children that changed under one parent when blocks were added or removed. When the title or the references differ, it sends the whole `<main>`. The browser replaces only those elements, so it keeps the rest of the page, its folds and its scroll position. Each update also lists each block's source line, and the browser rewrites only the `data-lsg-line` attributes that changed.

The plan first sent changed top-level blocks. The measurement on the largest page of logseq-encode-garden, a single top-level block of about 1,600 lines, showed why that was not enough: every keystroke resent the whole page, 105 ms at the median. Sending the deepest changed block, sending the buffer to the view before the server indexes it, and finding block lines by binary search brought it to 36 ms at the median and 75 ms at the 95th percentile. Rendering the page again takes about 28 ms of that, so a further gain needs the renderer to render one block.

Alternatives considered: send the whole page and let the browser compare (the prototype found sending and parsing 700 KB was the cost); compare only top-level blocks (simpler, measured too slow on a page that is one block).

### Name blocks by their first line, from anchors the renderer writes

`SiteOptions` gains `source_anchors: bool`. When it is on, the renderer writes `<span id="source-block-N">` for every block of the page's own outline, not only for those that search or references open. `lsg publish` and `lsg preview` leave it off, so their pages keep their bytes. The site thread knows the text it rendered from, turns each `N` into a line counted from 1, and writes `data-lsg-line` on the block's `<li>`. The line is the name the plugin host plan uses, and the edit request sends it back with the version.

Alternative considered: count the `<li>` elements in order and match them with the source's bullets. Rejected: an embed's blocks render as `<li>` elements too, so the count drifts on any page that embeds.

### Edit the block's own lines, and settle the edit on Neovim's next change

The browser opens a `<textarea>` with the block's own text, which it fetches from the view for the block's line and version, so the text is the Markdown, not the HTML. Enter sends `{ route, line, version, content }`. The main loop checks the version against the buffer's: an older version answers `stale` at once, because Neovim would drop the edit. Otherwise it replaces the block's own lines, from its bullet line to the line before the next bullet or the end of the page, outside code fences, keeping the bullet and the indentation and indenting each continuation line as the first line's text is indented. It sends the edit with `commands::send_edits` and keeps it as pending.

On the next change to that buffer, the main loop moves the block's line through each changed range that ends above it and checks that the block starting there holds the content. It answers the browser's request with the result. A pending edit with no change after 2 seconds answers `timeout`, and Neovim's answer `applied: false` answers `refused`. The 2 seconds is the plugin host plan's figure; the prototype measured 3 ms from edit to buffer.

Enter sends and Shift+Enter adds a line, because the editor holds one block: Logseq's Enter would start a new block, which this change does not offer, and sending on Enter is the closest match. Escape closes without a change, as in Logseq.

### Wait for a save when the garden must be prepared again

`render_text` answers `PrepareAgain` when the text changes something the prepared garden depends on, such as a link to a page with no file. Preparing again would read the file on disk, which lacks the unsaved text, so it cannot help until the person saves. The browser keeps its last drawing of the buffer for as long as the change waits, and shows a notice at the top of `<main>` with the reason. The main loop already hears when a file changes, from Neovim's `workspace/didChangeWatchedFiles` or its own watcher; it tells the site thread, which prepares the garden again once the garden has been quiet for 150 ms, as `lsg preview` does, and renders each shown page from its buffer.

### Guard the view against other sites

The view edits a buffer, so a page from another site must not reach it. The view answers only requests whose `Host` is its own `127.0.0.1:PORT`, which stops DNS rebinding, and accepts an edit only with a random token, written into its own pages and sent in an `X-Lsg-Live-Token` header. A page from another origin cannot add that header without a CORS preflight, which the view never approves. The token comes from the operating system's random source through the standard library's hash seed, so no dependency is added.

### Open the view with `:Lsg live` and `<localleader>V`

Following [Turn a Logseq feature into idiomatic LazyVim](../../../.claude/rules/logseq-to-lazyvim.md), the view is a `:Lsg` subcommand and a buffer-local key under `<localleader>`. `V` sits beside `v` for the preview: the same view of the page, live. `keys.live` sets or turns off the key, as the other keys do. No setup option is needed: the view costs nothing until it is opened.

`:Lsg live` sends `lsg.liveView` through the buffer's `lsg lsp` client and opens the answer with `vim.ui.open`, so it works with whatever browser the person's system opens.

### Logseq parity rule

The live view serves the pages `lsg preview` serves and adds or hides none, so the page cases of `.claude/rules/logseq-parity.md` follow the live-page-preview specification, which the spec cites. Logseq 0.10.15 has no web view of a file edited elsewhere; its own editor is the closest match, and the click-to-edit and Escape follow it.

## Risks / Trade-offs

- [The view prepares a second copy of the garden beside the language server's index, which costs memory and seconds when it starts.] → The view starts only on request. Sharing the index with the renderer is a larger change that the measurement can justify later.
- [A change that needs a new preparation shows only after a save.] → The notice says so and names the reason; the common cases, typing text and links to existing pages, render at once.
- [Neovim's 150 ms `debounce_text_changes` delays a change while the person types fast.] → The non-goal keeps the setting; the How To explains it.
- [Reading `<main>` into blocks by counting `<li>` tags assumes the renderer's own markup.] → Raw HTML in a block that opens an `<li>` without closing it would unbalance the count; then the view sends the whole `<main>`.
- [An edit from the browser while the person types in Neovim can land in a version Neovim no longer has.] → The version check refuses it at once, and a change after the edit that moves the block reports `stale`, never a false `landed`.
- [A browser tab left open keeps an event stream open.] → The stream ends when the tab closes or the language server exits, and each stream costs one thread that waits.

## Migration Plan

No migration. `lsg preview`, `\v`, published sites and their bytes stay as they are; the view, its command and its key are new.
