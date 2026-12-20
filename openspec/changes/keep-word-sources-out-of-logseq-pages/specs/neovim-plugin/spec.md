## ADDED Requirements

### Requirement: Turn off blink.cmp's word sources in a Logseq graph buffer

`lazy.lua` SHALL hold an optional spec for `saghen/blink.cmp` that disables, in a Markdown buffer of a Logseq graph, each configured source that lists plain words: blink.cmp's Buffer source, and the sources whose module is `blink-ripgrep`, `blink-cmp-dictionary`, `blink-cmp-words` or `blink-cmp-spell`. Each source SHALL keep its own `enabled` setting everywhere else: in a buffer of another type under the graph, in a buffer with no file, and outside a Logseq graph. The option `hide_word_sources = false` SHALL leave every source as its own setting decides. Logseq 0.10.15 opens a completion menu only after `/`, `<`, `::`, `#`, `[[` or `((`, and never for a plain word ([editor.cljs#L1875-L1935](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1875-L1935), [editor.cljs#L1605-L1610](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1605-L1610)).

The language server still chooses which pages, tags and properties to offer, and its own requirements cover each kind of page Logseq shows. This requirement changes only which other sources reach the menu, so the cases here are the ones the editor affects.

#### Scenario: Enter after a word with a page of words beside the journal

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
