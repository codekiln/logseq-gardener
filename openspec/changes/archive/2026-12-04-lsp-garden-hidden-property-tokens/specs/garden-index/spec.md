## ADDED Requirements

### Requirement: Garden-hidden properties among the syntax tokens

`IndexedDocument::syntax_tokens_hiding` SHALL return the tokens `syntax_tokens` returns, and SHALL also mark each property line whose key, in lower case, is one of the given keys as one `HiddenProperty` token from the key to the end of the value, leaving out every other token inside that range. `syntax_tokens` SHALL return what `syntax_tokens_hiding` returns with no keys.

#### Scenario: A key the garden hides

- **WHEN** a block of `pages/Notes.md` writes `Secret:: [[Pear]]` and `colour:: [[red]]`, and `syntax_tokens_hiding` is given `secret`
- **THEN** `Secret:: [[Pear]]` is one `HiddenProperty` token, and `colour` is a `PropertyKey` token followed by `[[red]]` as `Page`

#### Scenario: No keys given

- **WHEN** the same page's tokens come from `syntax_tokens`
- **THEN** `Secret` is a `PropertyKey` token followed by `[[Pear]]` as `Page`
