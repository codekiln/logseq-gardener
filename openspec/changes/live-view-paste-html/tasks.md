## 1. Convert HTML in the browser

- [x] 1.1 Add `htmlMarkdown` to `live.js`, a port of Logseq 0.10.15's `html-parser/convert` for Markdown with the differences the design names
- [x] 1.2 In the block editor's paste handler, use the converted Markdown in place of the plain text: send a block paste when it makes blocks, insert it at the caret when it doesn't, and keep the plain-text paste when it is `null`, inside a code fence, after `Mod+Shift+V`, or for HTML copied from the view

## 2. Test it

- [x] 2.1 Add checks to `.mise/tasks/live/editor-browser-test.py` for a nested HTML list, HTML headings, HTML with source whitespace, formatted text, a refused tag, an image with no `src`, HTML from the view, `Mod+Shift+V`, a table with source whitespace and a paste inside a code fence

## 3. Try it and document it

- [x] 3.1 Try pasting a list and headings copied from a web page with `mise run nvim:try` and Chromium on a copy of a garden
- [x] 3.2 Update the outline-editing page under `lsg/Ref/Logseq-Desktop-in-Neovim`, the How-To `lsg/How-To/See-a-Page-Live-in-a-Browser` and the book's live-view lesson
- [x] 3.3 Add the journal entry and the Changelog bullet
