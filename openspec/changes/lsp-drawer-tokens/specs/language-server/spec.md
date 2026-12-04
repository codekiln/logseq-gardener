## ADDED Requirements

### Requirement: Drawer lines in the semantic tokens

The server SHALL send each `Drawer` syntax token as `comment`, the type of a hidden property line, and the legend SHALL keep its types.

#### Scenario: A task's logbook

- **WHEN** `pages/Notes.md` writes `- TODO Pick [[Pear]]` with a `:LOGBOOK:` drawer holding one `CLOCK:` line, and a client asks for its tokens
- **THEN** `:LOGBOOK:`, the `CLOCK:` line and `:END:` are `comment` tokens, `TODO` is `keyword` and `[[Pear]]` is `class`
