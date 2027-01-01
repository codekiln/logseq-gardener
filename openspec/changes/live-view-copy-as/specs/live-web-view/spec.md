## ADDED Requirements

### Requirement: Copy blocks as text, OPML or HTML from the block menu

In the live view, the block menu SHALL list Copy / Export as.. after Copy block embed, and the selection menu SHALL list it after Copy, as `block-context-menu-content` and `custom-context-menu-content` do in [`content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L57-L63). The item SHALL open Logseq 0.10.15's export dialog, `export-blocks` in [`export.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/export.cljs), for the selected blocks: Text, OPML and HTML buttons, the result in a read-only text box, and the options Logseq shows for the chosen format:

- for Text: the indentation style (`dashes`, `spaces` or `no-indent`), `[[text]] -> text`, remove emphasis, remove #tags, newline after block, remove properties, and `level <=` with `all` or `1` to `9`;
- for OPML and HTML: `[[text]] -> text`, remove emphasis, remove #tags and `level <=`.

The dialog SHALL open on Text. Changing the format or an option SHALL show the new result. The dialog SHALL keep the indentation style and the remove options for the next time it opens, as Logseq keeps them. Copy to clipboard SHALL copy the result, as HTML as well as text for HTML, and SHALL then read Copied to clipboard!. Save to file SHALL save the result as a `.txt`, `.opml` or `.html` file. `Escape` or a click outside the dialog SHALL close it.

The dialog SHALL ask `lsg lsp` for the result with `/_lsg/live/export`, naming the page version, the first lines of the selected blocks, the format and the options. `lsg lsp` SHALL answer with what Logseq's `export-blocks-as-markdown`, `export-blocks-as-opml` and `export-blocks-as-html` in [`frontend/handler/export/`](https://github.com/logseq/logseq/tree/0.10.15/src/main/frontend/handler/export) give for the selected top-level blocks and their children:

- Text SHALL write each block at its level with tabs and, for `dashes`, a `-`; `no-indent` SHALL write each block's text without indentation;
- OPML SHALL write an OPML 2.0 document titled `untitled`, with one `<outline text="…">` per block;
- HTML SHALL write one `<ul>` with an `<li>` per block;
- a block reference SHALL be replaced by the referenced block's first line, and an embed of a block or a page by its blocks, to a depth of five embeds, as `replace-block&page-reference&embed` does;
- `level <= N` SHALL keep only the blocks whose level is `N` or less, counting a selected top-level block as level 1 and its children as level 2.

A line that starts no block, or a page version the editor has moved past, SHALL make the answer `stale`. The dialog SHALL ask about the version the view shows now, and SHALL say when the blocks it opened on are gone. Tab SHALL stay inside the dialog while it is open.

The dialog exports blocks of a page the view already shows. It follows a block reference or an embed as Logseq's exporter does, through the index's block ids and the page names Logseq's `db/get-page` resolves, and decides no page that `lsg` knows, so the page cases of Logseq parity don't apply beyond that: an embed of a page with no file SHALL give nothing, as Logseq's `get-page-content` gives nothing for it.

#### Scenario: Copy a block as text

- **WHEN** the buffer holds `- a **b** [[P]]\n\t- c\n` and the person chooses Copy / Export as.. on `a`
- **THEN** the dialog shows `- a **b** [[P]]\n\t- c` under Text

#### Scenario: Leave out brackets and emphasis

- **WHEN** the dialog shows `- a **b** [[P]]` and the person checks `[[text]] -> text` and remove emphasis
- **THEN** the dialog shows `- a b P`

#### Scenario: Copy as OPML

- **WHEN** the person chooses OPML for the blocks `- a` with the child `- c`
- **THEN** the dialog shows an OPML document whose body holds `<outline text="a">` with `<outline text="c"/>` inside it

#### Scenario: Copy as HTML

- **WHEN** the person chooses HTML for the block `- a **b**`
- **THEN** the dialog shows `<ul>` holding `<li>a <b>b</b></li>`, and Copy to clipboard puts it on the clipboard as HTML and as text

#### Scenario: A block reference shows the referenced text

- **WHEN** the block holds `- see ((<id>))` and the block with that id holds `- target`
- **THEN** the text result is `- see target`

#### Scenario: Keep only the top level

- **WHEN** the blocks are `- a\n\t- b` and the person chooses `level <=` `1`
- **THEN** the text result is `- a`

#### Scenario: The page changed

- **WHEN** Neovim changed the page after the view drew it, and the dialog asks for a result with the old version
- **THEN** the answer is `stale` and the dialog says so
