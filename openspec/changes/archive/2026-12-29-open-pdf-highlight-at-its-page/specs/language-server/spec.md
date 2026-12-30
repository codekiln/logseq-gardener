## ADDED Requirements

### Requirement: Link a PDF highlight to its page for gx

For `textDocument/documentLink`, the server SHALL also answer a link for each PDF highlight block and for each block reference or block embed of one, as a click on either opens the PDF at the highlight's page in Logseq 0.10.15 ([`block.cljs` reference](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L868-L922), [`block.cljs` prefix](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1975-L2000), [`open-block-ref!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/pdf/assets.cljs#L220-L237)).

A PDF highlight block is a block whose `ls-type::` is `annotation` and whose `hl-page::` is a whole number of 1 or more. Its PDF is the one its page's `file-path::` property names: a file of the garden's `assets/` folder, an absolute path or a `file:` URI, either one with percent escapes, or an `http` or `https` URL. A page with no `file-path::` whose title starts with `hls__` names `assets/<rest of the title>.pdf`, as Logseq does. A highlight whose PDF is a local file that does not exist, or that has no PDF, SHALL get no link.

The link for the highlight block SHALL cover the text of the block's bullet line, after the `- `. The link for a reference or embed SHALL cover the whole reference or embed. Each link SHALL target the PDF's `file:` URI, or its URL, followed by `#page=<n>`, and have the tooltip `Open <file name> at page <n>`.

The links name no page, so the page cases of the Logseq parity rule do not apply.

#### Scenario: A highlight block on its hls__ page

- **WHEN** `pages/hls__paper_1700000000000_0.md` holds `file-path:: ../assets/paper_1700000000000_0.pdf` and a block `- The key sentence` with `ls-type:: annotation`, `hl-page:: 3` and an `id::`, the PDF exists, and a client asks for that page's document links
- **THEN** the answer holds a link over `The key sentence` targeting the PDF's URI with `#page=3`, with the tooltip `Open paper_1700000000000_0.pdf at page 3`

#### Scenario: A reference to a highlight from a journal

- **WHEN** a journal holds `- see ((<id>))` where `<id>` is that highlight block's id
- **THEN** the journal's document links hold one over `((<id>))` with the same target

#### Scenario: An hls__ page without file-path

- **WHEN** `pages/hls__paper.md` has no `file-path::` and `assets/paper.pdf` exists
- **THEN** each highlight block on it targets `assets/paper.pdf` with its page

#### Scenario: A PDF that does not exist

- **WHEN** a highlight's page names `../assets/gone.pdf` and the file does not exist
- **THEN** neither the block nor a reference to it gets a link

#### Scenario: A block without ls-type annotation

- **WHEN** a block has `hl-page:: 3` and no `ls-type:: annotation`, or a reference names a block that is not a highlight
- **THEN** the answer holds no highlight link for it
