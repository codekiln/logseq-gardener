## ADDED Requirements

### Requirement: Block delimiters among the syntax tokens

`IndexedDocument::syntax_tokens` SHALL add a `BlockDelimiter` token for `#+BEGIN_` and the name after it, in any case, on the opening line of each block the parser reads, and one for `#+END_` and the name on its closing line. The options after the opening name and any text after the closing name SHALL stay outside the tokens. A Markdown quote, `> text`, SHALL add no `BlockDelimiter` token.

#### Scenario: A query and a code block

- **WHEN** `pages/Notes.md` writes `- #+BEGIN_QUERY`, `  {:query [[Pear]]}`, `  #+END_QUERY`, `- #+begin_src python`, `  x = 1` and `  #+end_src` on lines of their own
- **THEN** `#+BEGIN_QUERY`, `#+END_QUERY`, `#+begin_src` and `#+end_src` are `BlockDelimiter` tokens, and `python` has no token

#### Scenario: A query after property lines

- **WHEN** a block's first line is `-`, and the lines under it are `  query-table:: false`, `  #+BEGIN_QUERY`, `  {:query [[Pear]]}` and `  #+END_QUERY`
- **THEN** `#+BEGIN_QUERY` and `#+END_QUERY` are `BlockDelimiter` tokens

#### Scenario: A quote inside a note

- **WHEN** the page writes a `#+BEGIN_NOTE` block that holds a `#+BEGIN_QUOTE` block, then `- > md quote`
- **THEN** the tokens are `#+BEGIN_NOTE`, `#+BEGIN_QUOTE`, `#+END_QUOTE` and `#+END_NOTE` in that order, and the Markdown quote has none
