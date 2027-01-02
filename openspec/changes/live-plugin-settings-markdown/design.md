## Context

Logseq 0.10.15 passes each settings item's `description` through `marked.parse` and then through DOMPurify with its default settings, and draws the result as HTML. The live view's browser scripts, `live.js` and `host.mjs`, have no Markdown renderer and no sanitizer, and `lsg` has no Markdown-to-HTML code in Rust. The live view loads no third-party scripts: everything it runs ships inside `live.js`.

## Goals / Non-Goals

**Goals:**

- Show a description's Markdown formatted, as Logseq's panel does, for the Markdown plugin authors write in descriptions.
- Make it impossible for a description to run code or change the page outside its own paragraph.

**Non-Goals:**

- Matching every corner of `marked`, such as tables, footnotes, reference-style links or nested lists. A description that uses them still shows its text.
- Formatting an item's `title`, which Logseq also draws as text.

## Decisions

### Render in the browser with a small renderer in the live host module

The form is drawn in the browser, from a schema the plugin gave the host in the browser, and it must follow a schema change at once. Asking `lsg lsp` to render would add a round trip, a new server command and a Rust Markdown dependency for text the server never otherwise sees. Bundling `marked` and DOMPurify would add two third-party libraries to a page that ships none. A small renderer covers what descriptions use, and follows CommonMark's rules for the forms it handles, as `marked` does.

### Render to an HTML string, then clean it with an allow list, as Logseq does

The renderer escapes the text it writes and passes a description's own inline HTML through, as `marked` does. The cleaner parses the result with `DOMParser`, whose document runs no scripts and loads nothing, and copies into the form only allowed elements, such as `p`, `a`, `code`, `pre`, `strong`, `em`, `ul`, `li`, `kbd` and `img`, with only allowed attributes: `href` and `title` on a link, `src`, `alt` and `title` on an image. A link or image address must be `http:`, `https:`, `mailto:` or relative; any other address is dropped. An element not on the list is replaced by its text, as DOMPurify keeps the text of the elements it removes, except `script`, `style` and similar elements, whose content is dropped. Two separate steps keep the safety in the cleaner, so a renderer bug can't open a hole.

### Links open in a new tab

Logseq's desktop app opens a description's link in the system browser. In the live view, following a link in the same tab would leave the page, so each link gets `target="_blank"` and `rel="noopener noreferrer"`.

## Risks / Trade-offs

- [A description uses Markdown the renderer doesn't handle] → It shows as text, the same as today. A new form can be added when a plugin needs it.
- [The allow list misses an element a plugin uses] → The element's text still shows.
