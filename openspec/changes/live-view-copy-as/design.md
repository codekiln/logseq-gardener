**Decision:** `lsg lsp` builds the export. The browser's dialog sends the selection, the format and the options to a new request, `/_lsg/live/export`. The language server rebuilds the selected blocks' text the way Logseq's `tree->file-content` does, parses it with lsdoc, the mldoc port `lsg` already uses, and runs a Rust port of Logseq 0.10.15's text, OPML and HTML exporters over the parse. Block references and embeds are resolved through the garden index. PNG, the dialog's fourth format, is left for a later issue.

## Context

Logseq 0.10.15's Copy / Export as.. opens `export-blocks` ([`export.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/export.cljs)) for the selected top-level blocks. It builds their text with `tree->file-content` (each root at level 1, children indented with tabs), parses it with mldoc, and hands the parse to one of three exporters in [`frontend/handler/export/`](https://github.com/logseq/logseq/tree/0.10.15/src/main/frontend/handler/export):

- `text.cljs` writes a simple list of text, spaces, newlines and indents and merges them;
- `opml.cljs` builds `<outline>` elements with a zipper and pretty-prints the XML;
- `html.cljs` builds `<ul>` and `<li>` elements the same way.

`common.cljs` holds what they share: replacing block references and embeds, `keep-only-level<=n`, and the inline changes behind the checkboxes.

lsdoc parses Logseq Markdown into the same shapes as mldoc (`Bullet` is mldoc's unordered `Heading`, a `Properties` block after a bullet is its property drawer), checked against mldoc by lsdoc's own tests. The live view already answers `/_lsg/live/block` with the Markdown outline that Copy puts on the clipboard, from the version of the page the browser shows.

## Goals / Non-Goals

**Goals:**

- The item sits where Logseq has it, and the dialog looks and acts like Logseq's.
- Each format gives what Logseq gives for the same blocks and options.

**Non-Goals:**

- PNG, which draws the block as an image with `html2canvas`; the site loads no such library. [Issue #2408](https://github.com/codekiln/logseq-gardener/issues/2408) tracks it.
- Exporting a whole page, which Logseq offers from the page menu the live view doesn't have yet.
- `:export/bullet-indentation` from `config.edn`; `lsg` writes tabs, Logseq's default.
- Org-mode pages, which the live view doesn't edit.

## Decisions

### Build the export in `lsg lsp`, not in the browser

The exporters walk mldoc's parse, and `lsg` has that parse only in Rust. Writing them in the browser's script would need a second parser. The server also has the index that references and embeds need. So the browser asks for each result, as it asks for the block text.

### A Rust port that follows Logseq's structure

`crates/logseq-gardener-sdk/src/block_export.rs` keeps the names and order of Logseq's functions (`block-heading`, `merge-adjacent-spaces&newlines`, `keep-only-level<=n` and so on) so a reader can check it against Logseq. A text result goes through the same merging of spaces and newlines, twice, as `simple-asts->string` does. OPML and HTML build a small element tree and print it as Chromium's XSLT pretty-printer does: an element whose children are all elements puts each on its own line, indented two spaces; an element with text stays on one line.

Some differences are kept on purpose. The port escapes `&`, `<` and `>` in text: Logseq's `hiccups` writes text unescaped, so a block with `<` makes Logseq's XML fail to parse and its result unindented, where escaping gives valid XML in every case. And a Markdown list inside a block becomes a nested `<ul>` in HTML, where Logseq's zipper fails on it.

### Resolve references and embeds through the index

An `ExportSource` trait gives the exporters two things: the text of a block with its children, by id, and the text of a page, by name. `GardenIndex` implements it with `block` and `page_id`, as the embed view does. A reference takes the first line of the referenced block, and an embed its blocks, re-levelled under the embed, to a depth of five, as `replace-block&page-reference&embed` does.

### The request names the version, the blocks and the options

`GET /_lsg/live/export` takes `source`, `line`, `lines` and `version` as `/_lsg/live/block` does, plus `format` (`text`, `opml` or `html`), `indent`, `remove` (a comma list of `page-ref`, `emphasis`, `tag` and `property`), `newline` and `level`. The answer is `{ "text": … }`, or `stale` when the version or a line no longer matches. The outline the server exports keeps `id::` lines, as Logseq's block content does, where the Copy outline leaves them out.

### The dialog keeps Logseq's options for next time

Logseq stores the indentation style and the remove options in local storage and keeps the newline and level options until the app reloads. The dialog stores the first two in the browser's local storage and the others for the life of the page.

### Logseq parity rule

The dialog exports blocks of a page the view shows. It follows references and embeds as Logseq's exporter does, and decides no page that `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply beyond the embed of a page with no file, which the spec covers.

## Risks / Trade-offs

- [lsdoc's parse differs from mldoc's for an unusual block.] → lsdoc is tested against mldoc; a difference shows up as a different result in one block, and a unit test can pin it once found.
- [The exporters are a large port.] → Each format has unit tests with Logseq's output for the same input, and the browser check covers the dialog end to end.
- [Sibling pull requests change the same menu lists.] → The item is one entry in each list, so a conflict is one line.
