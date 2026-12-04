## ADDED Requirements

### Requirement: Finished tasks in the semantic tokens

The semantic token legend SHALL add the type `comment` after `enumMember` and SHALL list one modifier, `deprecated`. The server SHALL send each `Text` syntax token as `comment` and SHALL give every finished token the `deprecated` modifier, so an editor strikes the first line of a finished task through. No other token SHALL have a modifier.

#### Scenario: A finished task and an open one

- **WHEN** `pages/Notes.md` writes `- DONE Pick [[Pear]]` and `- TODO Eat`, and a client asks for its tokens
- **THEN** `DONE` as `keyword`, ` Pick ` as `comment` and `[[Pear]]` as `class` have the `deprecated` modifier, and `TODO` has none
