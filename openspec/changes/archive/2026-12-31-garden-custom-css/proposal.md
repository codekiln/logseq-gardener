## Why

Logseq users change how their graph looks with one file, `logseq/custom.css`, which Logseq 0.10.15 loads after its own styles for every graph and loads again when the file changes. codekiln's own example is a preference for finished tasks without a line through them ([Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)): in Logseq that is one rule in this file. The live view and `lsg preview` ignore the file, so a person who already keeps one sees a different page in the browser than in Logseq, and has to pass the file by hand to `lsg publish`. Reading the garden's own file in the two local views, with no flag, makes them look as Logseq does. Publishing stays opt-in, because a published site goes to readers who didn't choose the CSS ([Issue #2163](https://github.com/codekiln/logseq-gardener/issues/2163)).

## What Changes

- The live view (`\V`) and `lsg preview` (`\v`) load the garden's `logseq/custom.css` after `lsg`'s own styles, when the file exists and holds text.
- Saving `custom.css` restyles the open page: the preview reloads the page, and the live view swaps the stylesheet in place, keeping the page's scroll position and any block being edited.
- The file follows the rules `--stylesheet` has: a regular file with no symbolic link in the garden's `logseq/` folder or in its own name. A file that breaks a rule stops the preparation with an error that names the file.
- `lsg publish` is unchanged: it still loads a stylesheet only with `--stylesheet`.

## Capabilities

### New Capabilities

- `garden-custom-css`: the live view and the preview style pages with the garden's `logseq/custom.css`, and restyle them when the file changes.

### Modified Capabilities

None.

## Impact

- `crates/logseq-gardener-sdk/src/site/mod.rs` and `serving.rs`: a site option that reads the garden's `custom.css`, and a stylesheet link that names the file's contents, so a changed file is fetched again.
- `crates/logseq-gardener-lsp/src/features/watch.rs`: Neovim is asked to watch `logseq/custom.css` too.
- `crates/logseq-gardener-lsp/src/features/live/`: an update carries the stylesheet link when it changed, and `live.js` swaps it.
- Docs: [lsg/How-To/See-a-Page-Live-in-a-Browser](https://codekiln.github.io/logseq-gardener/lsg/How-To/See-a-Page-Live-in-a-Browser/), [lsg/How-To/Preview-a-Page-in-a-Browser](https://codekiln.github.io/logseq-gardener/lsg/How-To/Preview-a-Page-in-a-Browser/), and the Logseq Desktop in Neovim audit row for custom CSS.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
