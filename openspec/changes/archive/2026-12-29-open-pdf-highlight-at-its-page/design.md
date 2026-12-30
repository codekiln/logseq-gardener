## Context

Logseq 0.10.15 keeps a PDF highlight in two places. The PDF viewer writes the highlight's position, page and text to `assets/<name>.edn`, and writes a block to the page `hls__<name>` with hidden properties: `ls-type:: annotation`, `hl-page::` with the page number, `hl-color::` and `id::` ([`ensure-ref-block!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/pdf/assets.cljs#L181-L204)). It gives the `hls__` page the properties `file::`, a link to the PDF, and `file-path::`, the PDF's path ([`ensure-ref-page!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/pdf/assets.cljs#L149-L180)).

A click on the block's `P<n>` prefix, or on a block reference whose block has `ls-type:: annotation`, runs `open-block-ref!` ([`block.cljs` reference](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L868-L922), [`block.cljs` prefix](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1975-L2000)). That function takes the PDF from the page's `file-path::`, or `../assets/<name>.pdf` when the page has none, finds the highlight in the `.edn` file or falls back to `hl-page::`, and opens the PDF at that page ([`open-block-ref!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/pdf/assets.cljs#L220-L237)).

Today `gx` in LazyVim opens a PDF that a link names, at its first page, through the language server's document links and Neovim's `vim.ui.open`. Neovim has no PDF viewer, so the question is how to reach the right page in the reader the person already uses.

## Goals / Non-Goals

**Goals:**

- `gx` on a highlight block, or on a reference or embed of one, opens its PDF at its page, in the person's PDF reader, with no setup for the common Linux readers.
- Record why making a highlight stays in Logseq.

**Non-Goals:**

- Add a highlight from Neovim, such as a command that writes the copied text as a block with the page you name. Logseq's viewer would not draw such a highlight in the PDF, because only its `.edn` file places a highlight there. [Issue #1418](https://github.com/codekiln/logseq-gardener/issues/1418) closes with this recorded; a later issue can take it up if the need shows.
- Open the PDF at the highlight's spot on the page. Logseq scrolls to the highlight; a reader started from a command line takes a page at most.

## Decisions

### The server finds the page; the plugin tells the reader

The server answers a document link for each highlight block and for each reference or embed of one, targeting the PDF's `file:` URI with `#page=<n>`, the open parameter for a page that Adobe defined and that browsers follow. Every editor that follows document links gets the link, and a browser opens the page with no help.

Neovim's `gx` hands the URI to `vim.ui.open`, and a desktop PDF reader such as Papers takes a page only from its own command-line flag, such as `papers --page-index`. So the plugin maps `gx` in a graph buffer to a function that does what Neovim's `gx` does, with one difference: a `file:` URI of a `.pdf` with `#page=<n>` goes to a reader that is told the page.

Alternative: a server command that `gx` calls. Rejected, as other editors would get nothing, and the document link already carries what is needed.

### Use the system's PDF reader, told the page when lsg knows how

On Linux the plugin asks `xdg-mime query default application/pdf` which reader the desktop uses, and when that reader is one it knows, runs it with the reader's own page flag: `papers -i`, `evince -i`, `zathura -P`, `okular -p`, `sioyek --page`, or the browser with the `#page` URI. This follows how [VimTeX](https://github.com/lervag/vimtex/tree/master/autoload/vimtex/view) opens a PDF at a place: a short list of known viewers, each with its own command, and a general fallback. A `pdf_reader` option names any other reader's command, with `{file}` and `{page}` filled in.

When the reader is unknown, and on macOS and Windows, whose default openers take no page, the plugin opens the PDF with `vim.ui.open` and says which page the highlight is on.

Alternative: always open in a browser, which follows `#page`. Rejected: it moves the person out of the reader the system chose for PDFs.

### Read the page from `hl-page::`, not the `.edn` file

Logseq writes the same page number to both. `hl-page::` is in the page's Markdown, which the index already reads, and Logseq falls back to it when the `.edn` file lacks the highlight.

### Which pages the change touches

This change adds links to blocks; it decides nothing about which pages `lsg` knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

## Risks / Trade-offs

- [A reader's page flag changes] → Each known reader is one table row; `pdf_reader` lets the person name the command meanwhile.
- [`gx` is Neovim's own key, now mapped in graph buffers] → The mapping opens every other link as Neovim's `gx` does, and `keys.open_link = false` restores Neovim's own.
- [A highlight's text holds another link, such as a link to a file] → `gx` opens the link under the cursor and leaves the highlight's PDF closed, as the narrower link is the one the reader points at.
