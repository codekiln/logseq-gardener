## ADDED Requirements

### Requirement: Block delimiters in the semantic tokens

The server SHALL send each `BlockDelimiter` syntax token as `keyword`, the type of a task marker, and the legend SHALL keep its types.

#### Scenario: A query and a code block

- **WHEN** `pages/Notes.md` writes a `#+BEGIN_QUERY` block whose map names `[[Pear]]` and a `#+BEGIN_SRC python` block, and a client asks for its tokens
- **THEN** `#+BEGIN_QUERY`, `#+END_QUERY`, `#+BEGIN_SRC` and `#+END_SRC` are `keyword` tokens and `[[Pear]]` is `class`
