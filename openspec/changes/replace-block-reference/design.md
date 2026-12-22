## Context

Logseq 0.10.15 replaces a reference in two places. `mod+shift+r` runs `replace-block-reference-with-content-at-point`, which removes every property and the `:LOGBOOK:` drawer from the block's text ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3752-L3765)). The right-click menu's "Replace with text" removes only the built-in properties, such as `id::` and `collapsed::`, and "Replace with embed" writes `{{embed ((id))}}` ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3782-L3806), [`content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L319-L326)). Neither takes the block's children.

## Goals / Non-Goals

**Goals:**

- Replace the reference under the cursor with the block's text, or with an embed, in one key.
- Give every editor the same edit, as [Turn a Logseq feature into idiomatic LazyVim](../../../.rulesync/rules/logseq-to-lazyvim.md) asks for an action that writes to the file.

**Non-Goals:**

- Replacing an embed with the block's text, which Logseq doesn't offer.
- Replacing every reference to a block across the graph at once.

## Decisions

- **Server code actions, not a `workspace/executeCommand`.** A code action carries its edit, so any LSP editor shows and applies it from its code action menu, and LazyVim's `<leader>ca` and lsg's `\l` list it with no extra code. The kinds are `refactor.inline` for the text, since it inlines the block where it was referenced, and `refactor.rewrite` for the embed. `\rt` and `\re` ask for their kind with `only` and apply the action with the matching title.
- **Leave out every property, as `mod+shift+r` does.** The two Logseq paths disagree on user properties. A property line kept in the text, such as `colour:: red`, would become a property of the block that held the reference. Removing every property, as the keyboard path does, avoids that, and one behaviour is easier to learn than two.
- **Keep the block's later lines in the reference's block.** Each line after the first gets the indentation of the reference's bullet and two spaces, as Logseq writes a block's later lines, so the text stays in the block that held the reference. A blank line stays blank.
- **Offer nothing on a reference inside an embed or a labelled link.** Replacing the `((id))` of `{{embed ((id))}}` or `[label](((id)))` would leave broken markup, and Logseq's menu does not appear there. A reference to an id no block writes gets no action either.
- **`\r` for replace.** `\rt`, replace with text, and `\re`, replace with embed, sit beside `\yr` and `\ye`, which copy a reference and an embed. LazyVim maps `<localleader>r` only in Lua and Octo buffers, so nothing clashes in a Markdown buffer.

## Risks / Trade-offs

- [A person who relied on Logseq's menu keeping user properties gets them dropped] → The block itself keeps them, and `u` undoes the replacement.
