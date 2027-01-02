## 1. Renderer and cleaner

- [x] 1.1 Add a Markdown-to-HTML renderer to `host.mjs` for paragraphs, headings, lists, quotes, fenced and indented code, rules, and inline code, bold, italics, strikethrough, links, images, autolinks and line breaks, passing inline HTML through
- [x] 1.2 Add an allow-list cleaner that parses the HTML with `DOMParser` and copies only allowed elements, attributes and addresses, and makes each link open in a new tab
- [x] 1.3 Draw each settings item's `description` through both, and style the result in `live.css`

## 2. Tests

- [x] 2.1 Unit-test the renderer's output for each form, and the cleaner's removal of scripts, handlers, styles and `javascript:` links
- [x] 2.2 Check in the `live:plugin-browser-test` task that a description's Markdown draws as formatted elements and that a script in a description adds no element and runs nothing

## 3. Docs

- [x] 3.1 Say in `lsg/Ref/Plugin-Host-API` that `description` is Markdown
- [x] 3.2 Update the plugins row of the Logseq-Desktop-in-Neovim audit, the journal entry and the pull request's Changelog
