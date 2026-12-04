## ADDED Requirements

### Requirement: Macros in the semantic tokens

The semantic token legend SHALL add the type `function` after `string`, and the server SHALL send each `Macro` syntax token as `function`.

#### Scenario: A query and a page embed

- **WHEN** `pages/Notes.md` writes `- {{query (task TODO)}}`, `- {{embed [[Pear]]}}` and ``- `{{video x}}` ``, and a client asks for its tokens
- **THEN** `{{query`, `{{embed` and each `}}` are `function` tokens, `[[Pear]]` is `class`, and the inline code has no token
