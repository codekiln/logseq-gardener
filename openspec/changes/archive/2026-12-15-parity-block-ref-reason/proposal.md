## Why

`parity:pages` lists the block ids in Logseq's export as an expected difference, with the reason that `lsg` leaves them out because a UUID helps no one typing a link. The real reason is codekiln's page-existence rule, in [Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md): only `[[…]]` references make pages, and Logseq writes block references only as `((uuid))`. In the encode garden every block id in Logseq's export comes from a `((uuid))` reference or embed ([Issue #1035](https://github.com/codekiln/logseq-gardener/issues/1035)).

## What Changes

- `parity:pages` gives that reason for the block-id group and links the page.
- `lsg/Ref/Parity Tasks` explains the group the same way.
- The `parity-comparison-harness` requirement for expected differences states the reason.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `parity-comparison-harness`: the completion page check's block-id group takes its reason from the page-existence rule.

## Impact

- `scripts/parity/lsp_pages.py`, a docs page and the docs journal. No Rust code changes.

## Citations

- [Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)
- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
