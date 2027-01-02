## Why

Many Logseq plugins tell the person what they did, such as "Copied 3 blocks" or "No tasks found", with `logseq.UI.showMsg` ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L883-L890)). The live view's plugin host has no such call, so a ported plugin's report fails and the person sees nothing. The live view itself has no notices either: it writes a failed Copy page URL or a refused page menu item into a box above the page, and writes "Template already exists!" into the template form, where Logseq shows a notification. [Issue #2489](https://github.com/codekiln/logseq-gardener/issues/2489), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306), asks for Logseq's notices in the live view.

## What Changes

- The live view draws notices in a stack at the top right, as Logseq 0.10.15 draws its notifications: an icon for the status, the text, a close button, and Clear all when more than one notice shows. An error notice is announced to screen readers as an alert, any other as a status.
- The live plugin host gains `host.showMsg(content, status, { key, timeout })` and `host.closeMsg(key)`, with Logseq's arguments, defaults and answer: the notice closes after `timeout` milliseconds, after 2 seconds with no timeout, or never with `timeout` `0` or an error with no timeout; a `key` already on screen replaces that notice; the call answers with the key.
- Content is drawn as text. Content in Logseq's Hiccup form shows as its text, unparsed.
- The live view's own results that belong to no block, such as the browser refusing the clipboard, show as a warning notice instead of the box above the page. "Template already exists!" shows as an error notice, as in Logseq, and the form stays open.
- The published host doesn't offer the calls, and the host API stays at version `1`.
- The Plugin Host API reference, the How To for site plugins and the plugins row of the Logseq-Desktop-in-Neovim audit show the calls; the Changelog says so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-plugin-host`: a new requirement for a plugin's messages.
- `live-web-view`: a new requirement for the notice stack and the view's own results in it, and the template form's warning moves into a notice.
- `published-plugin-host`: the Host API requirement leaves `showMsg` and `closeMsg` out of the published host.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/live.js`, `live.css` and `host.mjs`, and `crates/logseq-gardener-sdk/src/site/host.mjs`.
- `tests/live-host.test.cjs`, `tests/live-view.test.cjs` and the browser tests of live plugins, the block menu and published plugins.
- Docs: `lsg/Ref/Plugin-Host-API`, `lsg/How-To/Add-a-Site-Plugin`, and the Logseq-Desktop-in-Neovim audit row for plugins.
