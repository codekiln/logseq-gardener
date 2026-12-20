## ADDED Requirements

### Requirement: Turn off blink.cmp's word sources in a Logseq graph buffer

`lazy.lua` SHALL hold an optional spec for `saghen/blink.cmp` that disables, in a Markdown buffer of a Logseq graph, each configured source that lists plain words: blink.cmp's Buffer source, and the sources whose module is `blink-ripgrep`, `blink-cmp-dictionary`, `blink-cmp-words` or `blink-cmp-spell`. Each source SHALL keep its own `enabled` setting everywhere else: in a buffer of another type under the graph, in a buffer with no file, and outside a Logseq graph. With `hide_word_sources = false`, the plugin SHALL leave every source's `enabled` setting unchanged. Logseq 0.10.15 opens a completion menu only after `/`, `<`, `::`, `#`, `[[` or `((`, and never for a plain word ([editor.cljs#L1875-L1935](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1875-L1935), [editor.cljs#L1605-L1610](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1605-L1610)).

This requirement turns blink.cmp sources off and leaves the page names to the language server, whose own requirements cover each kind of page Logseq shows, from aliases to journals with no file. The scenarios cover the buffers where the plugin turns sources off or leaves them on: a journal beside another Markdown file, a journal opened with `\jj`, and a Markdown file outside a graph.

#### Scenario: Enter after `thought` with a Markdown file open beside the journal

- **WHEN** blink.cmp is installed, a Markdown file that holds `thought` and `thoughts` is open in a split beside today's journal, and the user types `- Capture a thought` in the journal
- **THEN** the completion menu offers no item from the Buffer source
- **AND** Enter at the end of the line starts a new block

#### Scenario: Page names after `[[` in a journal that `\jj` opened

- **WHEN** the user opens today's journal with `\jj` and types `[[Rec`
- **THEN** the completion menu lists `Recipes`
- **AND** every item in the menu comes from the language server

#### Scenario: A Markdown file outside a Logseq graph

- **WHEN** the user types in a Markdown file with no `logseq/config.edn` at or above it
- **THEN** the Buffer source is on as LazyVim sets it
