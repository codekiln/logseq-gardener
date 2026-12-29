## Why

When a garden writes a page name in several letter cases and no file holds the page, Logseq 0.10.15 shows one spelling in its `[[` menu, and `lsg` should show the same one. Since #1204, completion also orders tied names by a hash of that spelling, so a different spelling can change which names make the menu's cut. The language server chose a spelling by its own rule, apart from the publisher's. On codekiln's encode garden it offered `Author` where Logseq keeps `author`, the name of a property key, and 18 pages in all differ. Logseq's parser decides the spelling, and the publisher already follows most of it, so the language server takes the same rule rather than a second one. The design's Context gives Logseq's source and the measurement.

## What Changes

- The language server spells a page that no file holds as Logseq does: the first file in Logseq's read order spells it, journals first and newest first. A property key counts as a name the file writes, in lower case. In a file that writes the name in several spellings, the spelling Logseq's parser keeps wins. Completion, the `{{namespace}}` hover and the name a new page would take all use this spelling.
- The publisher counts a block's property keys when it chooses among the spellings one file writes, as the language server does.
- `mise run parity:pages` lists the pages that completion offers in a different letter case from Logseq's title, and `--check` fails on them.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: completion offers a page that only references create in Logseq's spelling, not in the spelling of the first document by path.
- `language-server`: the `{{namespace}}` hover lists such a page in Logseq's spelling.
- `reference-only-pages`: a property key counts as a name a block writes when one file writes several spellings.
- `parity-comparison-harness`: `parity:pages` reports pages offered in a different spelling.

## Impact

- `crates/logseq-gardener-sdk/src/index/`: the index records which documents write each property key and which names a document writes in several spellings, and chooses a spelling from them.
- `crates/logseq-gardener-sdk/src/title_spellings.rs` and `reference_only.rs`: the publisher's rule for one file's spellings counts property keys.
- `scripts/parity/lsp_pages.py` and `.mise/tasks/parity/pages`: the spelling report.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
