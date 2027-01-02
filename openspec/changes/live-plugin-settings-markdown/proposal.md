## Why

The live view's settings form, added in [Issue #2492](https://github.com/codekiln/logseq-gardener/issues/2492), shows each schema item's `description` as plain text, so a plugin's links, code and emphasis show as raw Markdown such as `**bold**` and `[docs](https://…)`. Logseq 0.10.15 turns the description into HTML with `marked` and cleans it with DOMPurify before it draws it ([`plugins_settings.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/plugins_settings.cljs#L9-L19), [`plugin.cljs` `markdown-to-html`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/plugin.cljs#L42-L48)). [Issue #2505](https://github.com/codekiln/logseq-gardener/issues/2505) asks for the same formatting in the live view.

## What Changes

- The settings form draws each item's `description` as formatted Markdown: paragraphs, headings, lists, quotes, code blocks, inline code, bold, italics, strikethrough, links, images and the inline HTML a plugin writes in a description, such as `<br>` or `<kbd>`.
- Only an allowed list of elements and attributes reaches the page. A description can't add a script, an event handler, a style, a form or a `javascript:` link.
- A link in a description opens in a new tab, so following it doesn't leave the live view.
- The Plugin Host API reference and the audit's plugins row say descriptions are Markdown.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-plugin-host`: the settings form draws each item's `description` as cleaned Markdown instead of text.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/host.mjs`, `live.js` and `live.css`.
- `tests/live-host.test.cjs` and the `live:plugin-browser-test` task.
- Docs: `lsg/Ref/Plugin-Host-API` and the Logseq-Desktop-in-Neovim audit.
