## Why

In Logseq, a person turns a block into a template from the block's right-click menu: Make a Template asks for a name and writes `template::`. The live view's block menu ([PR #2349](https://github.com/codekiln/logseq-gardener/pull/2349)) leaves the item out, so a person in the browser has to type the property by hand and can't tell whether another template already has the name. [Issue #2374](https://github.com/codekiln/logseq-gardener/issues/2374) asks for the item, as part of [Issue #2350](https://github.com/codekiln/logseq-gardener/issues/2350).

## What Changes

- The live view's block menu gets Make a Template where Logseq 0.10.15 has it, after Delete. Choosing it shows Logseq's form in the menu: "What's the template's name?", a name field and Submit.
- For a block with children, the form shows Logseq's "Including the parent block in the template?" switch, on by default. Turning it off also writes `template-including-parent:: false`.
- A name that another template of the garden already has, in any letter case, is refused with Logseq's warning, "Template already exists!", shown in the form, which stays open.
- The edit request takes a new action, `template`, that writes the properties on the request's block in one edit.
- The How To for the live view, the audit's block menu row and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement adds Make a Template to the block menu, and the edit request takes the `template` action.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/`: `live.js` and `live.css` draw the item and its form; `http.rs`, `mod.rs` and `blocks.rs` take the `template` action.
- `crates/logseq-gardener-sdk/src/index/templates.rs`: whether the garden has a template of a name, as Logseq's `template-exists?` reads it.
- Tests: unit tests, `tests/lsp_live_view.rs`, and the block menu's browser check.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser` and the Logseq-Desktop-in-Neovim audit.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
