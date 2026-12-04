## ADDED Requirements

### Requirement: Highlights in the semantic tokens

The semantic token legend SHALL add the type `string` after `comment`, and the server SHALL send each `Highlight` syntax token as `string`. A highlight on the first line of a finished task SHALL have the `deprecated` modifier.

#### Scenario: Highlights with a link and on a finished task

- **WHEN** `pages/Notes.md` writes `- Eat ^^ripe [[Pear]] now^^ and ==soon==` and `- DONE ^^Pick^^`, and a client asks for its tokens
- **THEN** `^^ripe `, ` now^^` and `==soon==` are `string` tokens without modifiers, `[[Pear]]` is `class`, and `^^Pick^^` is `string` with the `deprecated` modifier
