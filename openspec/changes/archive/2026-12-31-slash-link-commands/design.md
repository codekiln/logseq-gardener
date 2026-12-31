## Context

Logseq 0.10.15's `/Link` first replaces the typed command with `/link`, then shows two input boxes, `Link` and `Label`, with the focus in `Link` ([`link-steps` in `commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L55-L73), [menu entries](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L229-L230)). When both boxes hold text, it writes `[label](url)` in place of `/link`; when either is blank, it writes nothing. `/Image link` writes `![label](url)` and needs only the URL ([`handle-command-input` in `editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1798-L1823), [`get-link` and `get-image-link`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1775-L1792)).

Every `/` command in `lsg` is a completion item from `lsg lsp`, and a command that writes text puts the cursor where Logseq does with a snippet's `$0`.

## Goals / Non-Goals

**Goals:**

- Offer `Link` and `Image link` in the `/` menu, in Logseq's order, so the menu matches what a Logseq user expects.
- Ask for the URL first and the label next, as Logseq does, in a way every editor that takes LSP snippets gets.

**Non-Goals:**

- Refusing a link with a blank label. A snippet cannot refuse; the person sees `[](url)` and can type the label or undo.
- Org-mode links. `lsg` edits Markdown gardens.

## Decisions

**A snippet with two stops, not a prompt.** Following [Turn a Logseq feature into idiomatic LazyVim](../../../.claude/rules/logseq-to-lazyvim.md), Logseq's input boxes could become `vim.ui.input` prompts or a snippet. The item writes `[$2]($1)$0`: the cursor starts at the URL, `Tab` moves it to the label, and `Tab` again moves past the link, which is how LazyVim's other snippets move. The edit stays in the language server, so every editor gets it, and the menu entry stays an ordinary completion item. Prompts would need a server command and Lua for one menu entry, and would take the person out of the line they are writing.

**A second stop on the candidate.** The completion candidate gains `second_stop`, a byte offset the snippet's `$2` goes to. Only the link commands set it, so the other commands keep their single `$0`. A client without snippets gets plain text with the cursor at the URL, as with every other command.

## Risks / Trade-offs

- [A client that takes snippets but cannot jump between stops leaves the cursor at the URL] → The person types the label by moving the cursor, as with plain text.
