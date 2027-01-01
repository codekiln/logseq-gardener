## Context

Decision first: the browser converts the clipboard's HTML to Markdown with a port of Logseq 0.10.15's `html-parser/convert`, and hands the Markdown to the block paste that [PR #2274](https://github.com/codekiln/logseq-gardener/pull/2274) added. `lsg lsp` doesn't change.

The options weighed:

- **Convert in the browser.** The browser has an HTML parser in `DOMParser`, and the paste event already runs there and must decide at once whether to stop the default paste. The port is one function in `live.js` that walks the parsed document. A test needs Chromium, which the live view's browser tests already use.
- **Convert in `lsg lsp`.** Rust tests would run without a browser, but `lsg lsp` would need an HTML parser crate such as `html5ever`, and the browser would send the HTML to the server only to learn whether the paste makes blocks, a round trip inside a paste event that must answer at once.

The browser wins because it needs no new dependency and keeps the decision where the event is.

Logseq 0.10.15's `editor-on-paste!` reads `text/html` and `text/plain` ([`paste.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L240-L260)). Outside a code block, `paste-copied-text` converts non-blank HTML with `html-parser/convert`; when the result isn't blank it replaces the plain text, and then the usual tests run on it: Markdown blocks, then paragraphs, then an insert at the caret ([L155-L177](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L155-L177)). When the converter throws, Logseq logs it and uses the plain text. Inside a code block Logseq pastes the plain text at the caret.

`html-parser/convert` ([`html_parser.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/html_parser.cljs)) parses the HTML with hickory, decodes entities and walks the tree, writing Markdown for each element:

- `h1`–`h6`: `#` signs, a space and the children joined by spaces, then a line break.
- `li`: a tab for each list level past the first, `- ` and the children. `ul`, `ol` and `dl` raise the level for their children.
- `p`, `div`, `ul`, `ol`, `dl`, `pre`, `blockquote`, `hr` and `table`: the content between blank lines. `li` and `tr` end with a line break.
- `b`/`strong` `**`, `i`/`em` `*` (or `**` when its style is bold), `del`/`s`/`strike` `~~`, `mark` `==`, `u`/`ins` nothing, and a `span` the markers its style asks for. A marker that the content already starts with isn't added again.
- `a` with an `href`: `[label](href)`; without one, nothing. `img`: `![alt](src)`, except a `data:` URL that isn't base64.
- `code`: backticks when its first child is text; inside `pre`, the text alone. `pre`: a fence around its trimmed text, unless it starts with one.
- `blockquote`: `> ` before its content. `br`: a line break. `hr`: `---`. `dt` and `dd`: a line, and `: ` before the definition. `tr`: a Markdown table row, and `thead` a separator row after its rows.
- `img` without `src` throws, so the plain text is pasted.
- `script`, `style`, `svg` and the other denied tags: nothing. `aside`, `center`, `figure`, `figcaption`, `fieldset`, `footer` and `header` throw, so the plain text is pasted.
- Text as it is, whitespace included. The result is trimmed, runs of blank lines become one, and `-` lines at the end are dropped.

## Goals / Non-Goals

**Goals:**

- Pasting a list or headings copied from a web page gives the blocks Logseq 0.10.15 gives, with nesting kept, in one undo step in Neovim.
- Pasting other HTML, such as a bold phrase or a link, inserts the Markdown Logseq inserts.

**Non-Goals:**

- Paste a URL as a link or a `{{video}}` macro, and paste a URL over selected text as a link, as Logseq's URL rules do. These rules run before the HTML conversion in Logseq and are their own change.
- Paste files and images from the clipboard as assets, as Logseq's `paste-file-if-exists` does.

## Decisions

### Port `html-parser/convert` to one function in `live.js`

`htmlMarkdown(html)` parses the HTML with `DOMParser`, walks `document.body` as Logseq walks hickory's tree, and returns the Markdown, or `null` when the result is blank or a refused tag appears. `DOMParser` decodes entities, as Logseq's decoding does. `head` is left out, as Logseq's `:head` case does.

The port keeps Logseq's output, including the parts that look odd, such as an `a` without `href` losing its text, so a paste gives the blocks Logseq gives. It differs where Logseq's output isn't what the page showed:

- Whitespace text directly inside `ul`, `ol`, `dl`, `table`, `thead`, `tbody` and `tfoot` is left out, as the browser leaves it out when it draws the list or table. Logseq keeps it, and the final trim then takes the first item's indentation but not the others', so in HTML whose source indents its `li` tags every item after the first becomes a child of the first. A browser test pastes such HTML.
- A table keeps only its cells, and its separator row has one `----` cell for each cell of the header row. Logseq joins the whitespace between cells as empty cells and puts blank lines between rows, which splits a table into a block for each row, and its count of header cells is often wrong.
- HTML comments are left out. Logseq removes only the clipboard's `<!--StartFragment-->` and `<!--EndFragment-->` markers and keeps other comments as text.
- A link around an image becomes `[![alt](src)](href)`. Logseq writes the hiccup into a `#+BEGIN_EXPORT hiccup` block, which `lsg` doesn't draw.

### Use the Markdown in place of the plain text, as Logseq does

On a paste in the block editor outside a code fence, the browser converts `text/html` when the clipboard has it. When the result isn't `null`, it takes the place of the plain text for the tests the block paste already runs. When those tests pass, the browser sends `paste` with the Markdown, and `lsg lsp` places the blocks as it does for pasted plain text. When they fail, the browser inserts the Markdown at the caret in place of the selection with `document.execCommand('insertText')`, which keeps the text field's own undo, and stops the default paste. When the Markdown equals the plain text, the browser keeps the default paste, which gives the same text.

### Paste plain text with Mod+Shift+V, and for HTML copied from the view itself

`Mod+Shift+V` (`Cmd+Shift+V` on macOS, `Ctrl+Shift+V` elsewhere) keeps the browser's plain-text paste at the caret, as Logseq's `:editor/paste-text-in-one-block-at-point` does ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L264-L265)). Code copied from an editor such as VS Code arrives as HTML with a `div` for each line, which the conversion turns into a block for each line, as in Logseq, so the key is how a person keeps such a paste in one block.

HTML that holds the live view's own address was copied from the view, whose bullets are links back to it. Logseq copies blocks in a clipboard format of its own; the view has none, so this paste keeps the plain text, as it did before this change.

## Risks / Trade-offs

- [A site's HTML holds tags the port doesn't name, such as `section` or `article`] → They pass their children through, as Logseq's `:else` case does, so their text arrives.
- [Leaving out whitespace between list items gives other blocks than Logseq for indented HTML] → The blocks match the list the person saw on the page, which Logseq's don't.
