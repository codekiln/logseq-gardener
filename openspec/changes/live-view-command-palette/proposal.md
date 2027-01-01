## Why

The live view now has Logseq's keys for outlining, tasks, links, selection, folding and undo, and a person who doesn't know a key has no way to find it in the browser. Logseq opens a command palette with `Mod+Shift+P` that lists each command with its key ([Issue #2334](https://github.com/codekiln/logseq-gardener/issues/2334), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). The palette is also where plugins will add commands, in [Issue #2335](https://github.com/codekiln/logseq-gardener/issues/2335).

## What Changes

- `Mod+Shift+P` in the live view opens a command palette, as Logseq 0.10.15's `:command-palette/toggle` does. It lists the live view's commands that Logseq's palette lists, each with Logseq's name and the key that runs it.
- Typing filters the list with Logseq's fuzzy score, the one the site's All pages and search already use from `site/fuzzy.js`. Up and Down move through the list, Enter or a click runs the command, and Escape closes the palette.
- A command runs where the palette opened: on the block being edited, on the selected blocks, or on the page. The palette lists only the commands that act there.
- The commands are kept in one list in `live.js`, each with Logseq's id, name and key, so #2335 can add plugin commands to it.
- The How To for the live view, the Search page of the Logseq-Desktop-in-Neovim audit and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement opens a command palette with `Mod+Shift+P`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/`: `live.js` and `live.css` add the palette; `site.rs` puts the shared fuzzy score into the live view's script.
- `crates/logseq-gardener-sdk/src/site/`: exposes `fuzzy.js` to the live view.
- Tests: a browser check, `mise run live:palette-browser-test`, run in CI.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser` and the Search page of the Logseq-Desktop-in-Neovim audit.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
