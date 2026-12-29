## ADDED Requirements

### Requirement: Answer completion of the flashcard slash commands

After a `/`, the server SHALL offer `Cards` and `Cloze` after `Code block`, in the order Logseq 0.10.15 registers them after its built-in commands ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L770-L777), appended through `*extend-slash-commands` in [`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L307)). `Cards` SHALL write `{{cards }}` and `Cloze` SHALL write `{{cloze }}`, each as a command that writes text, with the cursor before the closing `}}`, where Logseq's `:backward-pos 2` puts it. These commands write a macro and decide no page that `lsg` knows, so the page cases of Logseq parity do not apply.

#### Scenario: A deck from the slash menu

- **WHEN** a client that takes snippets asks for completion after `- /cards`
- **THEN** the item `Cards` inserts the snippet `{{cards $0\}\}`

#### Scenario: A cloze inside a line

- **WHEN** a client that takes no snippets applies the item `Cloze` in `- Use /cloz to open a fold` with the cursor after `/cloz`
- **THEN** the item's `detail` is `{{cloze }}`, and the line reads `- Use {{cloze }} to open a fold`

#### Scenario: Logseq's order after a bare slash

- **WHEN** a buffer holds `- /` with the cursor at its end and the client asks for completion
- **THEN** `Cards` follows `Code block`, and `Cloze` follows `Cards`
