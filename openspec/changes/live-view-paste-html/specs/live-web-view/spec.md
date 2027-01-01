## ADDED Requirements

### Requirement: Paste a web page's HTML in the block editor

In the live view's block editor, outside a code fence, a paste whose clipboard holds `text/html` SHALL convert the HTML to Markdown as Logseq 0.10.15's `html-parser/convert` does ([`html_parser.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/html_parser.cljs)), and SHALL use the Markdown in place of the plain text, as `paste-copied-text` does ([`paste.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L155-L177)):

- Markdown that makes blocks, as the requirement `Paste blocks in the block editor` tests pasted text, SHALL become those blocks, placed as that requirement places them, in one `workspace/applyEdit` and one undo step in Neovim. Each list item SHALL be a block, a nested list SHALL give child blocks, and each heading SHALL be a block that keeps its `#` signs.
- Other Markdown SHALL go in at the caret in place of the selection.
- HTML that converts to blank text, or that holds a tag Logseq's converter refuses, such as `figure` or `header`, or an image with no `src`, SHALL keep the plain-text paste.
- A paste started with `Mod+Shift+V`, as Logseq's raw paste is, and HTML that holds the live view's own address SHALL keep the plain-text paste.

The design lists the conversions that differ from Logseq's: whitespace between list items and table rows, a table's cells, a link around an image and HTML comments.

A paste changes blocks within one page and decides no page `lsg` knows. A page reference in pasted text makes a page as a reference typed in Neovim does, so the page cases of Logseq parity follow the requirement `Draw the page from the buffer`.

#### Scenario: Paste a nested HTML list

- **WHEN** the person edits the block `third` at the end of a page and pastes HTML `<ul><li>a<ul><li>b</li></ul></li><li>c</li></ul>` with the plain text `a\nb\nc`
- **THEN** the buffer ends with `- third\n- a\n\t- b\n- c\n`, unsaved, in one undo step, and the editor opens at the end of `c`

#### Scenario: Paste HTML headings

- **WHEN** the person edits the block `third` and pastes HTML `<h2>Title</h2><p>Text</p><h3>Sub</h3>`
- **THEN** the buffer ends with `- third\n- ## Title\n\n  Text\n- ### Sub\n`, as Logseq's parser puts a paragraph under the heading above it

#### Scenario: Paste HTML with whitespace between the tags

- **WHEN** the person pastes HTML whose source puts a line break and spaces before each `<li>` of a nested list
- **THEN** the blocks are the same as for the HTML without the whitespace

#### Scenario: Paste formatted text

- **WHEN** the person edits the block `third` with the caret after `th` and pastes HTML `<b>bold</b> and <a href="https://example.com">link</a>`
- **THEN** the editor holds `th**bold** and [link](https://example.com)ird`, and no request is sent until the person leaves the editor

#### Scenario: Paste HTML Logseq's converter refuses

- **WHEN** the person pastes HTML `<figure>one</figure>` with the plain text `one`
- **THEN** the text `one` goes in at the caret

#### Scenario: Paste plain text with Mod+Shift+V

- **WHEN** the person presses `Mod+Shift+V` with HTML `<ul><li>a</li><li>b</li></ul>` and the plain text `a\n\nb` on the clipboard
- **THEN** the plain text goes in at the caret

#### Scenario: Paste blocks copied from the live view

- **WHEN** the person pastes HTML copied from the live view, whose bullets link to the view's address
- **THEN** the plain text goes in as it did before HTML was converted

#### Scenario: Paste HTML inside a code fence

- **WHEN** the caret is inside a code fence and the person pastes HTML `<ul><li>a</li></ul>` with the plain text `a`
- **THEN** the text `a` goes in at the caret, inside the fence
