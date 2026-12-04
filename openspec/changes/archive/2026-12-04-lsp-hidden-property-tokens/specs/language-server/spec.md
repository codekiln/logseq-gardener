## ADDED Requirements

### Requirement: Hidden properties in the semantic tokens

The server SHALL send each `HiddenProperty` syntax token as `comment`, with no modifier.

#### Scenario: A folded block

- **WHEN** a block of `pages/Notes.md` writes `- Pick [[Pear]]`, then `collapsed:: true` and `colour:: [[red]]`, and a client asks for its tokens
- **THEN** `[[Pear]]` is `class`, `collapsed:: true` is `comment`, `colour` is `property` and `[[red]]` is `class`, in that order
