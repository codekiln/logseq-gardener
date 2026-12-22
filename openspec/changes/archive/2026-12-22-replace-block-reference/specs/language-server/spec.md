## ADDED Requirements

### Requirement: Replace a block reference with the block's text or an embed

The `initialize` response SHALL list `refactor.inline` and `refactor.rewrite` among `codeActionProvider.codeActionKinds`. For `textDocument/codeAction`, when the requested range touches a `((id))` whose id a block writes, the server SHALL answer with an action titled `Replace with text`, of the kind `refactor.inline`, and an action titled `Replace with embed`, of the kind `refactor.rewrite`, as Logseq 0.10.15 offers on a reference ([`content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L319-L326)).

`Replace with text` SHALL put in place of `((id))` the block's lines without its children, its dash, its property lines and its `:LOGBOOK:` drawer, as Logseq's `mod+shift+r` does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3752-L3765)). Each line after the first that holds text SHALL start with the indentation of the reference's bullet and two spaces. `Replace with embed` SHALL put `{{embed ((id))}}` in place of `((id))`.

The server SHALL offer neither action for a `((id))` inside an embed or a labelled link, or for an id that no block writes. The `only` list SHALL take each action as it takes any action of its kind. The request SHALL follow unsaved edits of the document.

#### Scenario: Replace a reference with a one-line block's text

- **WHEN** a client asks for code actions with the cursor on `((66f1a2b0-0000-4000-8000-000000000001))` in `- Compare with ((66f1a2b0-0000-4000-8000-000000000001)).`, and that block reads `- An apple is red or green.` with `id::` and `colour::` lines
- **THEN** the answer holds `Replace with text`, whose edit writes `An apple is red or green.` in place of the reference, and `Replace with embed`, whose edit writes `{{embed ((66f1a2b0-0000-4000-8000-000000000001))}}`

#### Scenario: A block with several lines stays in the reference's block

- **WHEN** the referenced block has a second line, a blank line and a third line after its properties and logbook, and the reference sits in a block indented with one tab
- **THEN** the text holds the first line, the second line after a tab and two spaces, an empty line, and the third line after a tab and two spaces

#### Scenario: The only list picks one action

- **WHEN** a client asks on the same reference with `only` set to `refactor.inline`, and then to `refactor.rewrite`
- **THEN** the first answer holds only `Replace with text` and the second only `Replace with embed`

#### Scenario: No action outside a plain reference

- **WHEN** a client asks on plain text, on the `((id))` of `{{embed ((id))}}` or `[label](((id)))`, or on a reference to an id no block writes
- **THEN** the answer holds neither action
