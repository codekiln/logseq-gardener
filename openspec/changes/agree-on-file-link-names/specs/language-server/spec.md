## ADDED Requirements

### Requirement: Read a Markdown link to a file as a page link

The language server SHALL read a Markdown link to a file in block text as a link to the page named by the first plain text of its label, as Logseq 0.10.15's `get-page-reference` does ([`block.cljs` L37-L66](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L37-L66)). A link in a property value SHALL name no page, and an asset path SHALL name no page for itself or its folders.

#### Scenario: A file link in a block
- **WHEN** a block writes `[terminology.md](terminology.md)`
- **THEN** completion, hover and references know the page `terminology.md`

#### Scenario: A file link in a property value
- **WHEN** a page writes `source-md:: [Report.md](../assets/Report.md)`
- **THEN** no page `Report.md` is known

#### Scenario: An asset path
- **WHEN** a block writes `[[../assets/report.pdf]]`
- **THEN** neither `../assets` nor `..` is a page
