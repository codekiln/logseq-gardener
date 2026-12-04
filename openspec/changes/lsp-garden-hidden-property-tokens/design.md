## Context

`lsg lsp` answers `textDocument/semanticTokens/full` with the tokens `IndexedDocument::syntax_tokens` lists. Since [PR #850](https://github.com/codekiln/logseq-gardener/pull/850), a property line whose key is on Logseq's built-in hidden list is one `HiddenProperty` token, which the server sends as `comment`.

Logseq 0.10.15's [`hidden-properties`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L18-L24) is the union of that built-in list and the keys of the garden's `:block-hidden-properties`, and the block view leaves out both. `GardenSettings::read` already reads the setting, in lower case, into `hidden_properties`; publishing and property key completion use it. `IndexedDocument` holds no settings, so `syntax_tokens` cannot see it.

## Goals / Non-Goals

**Goals:**

- A line whose key the garden lists in `:block-hidden-properties` is dimmed in Neovim like the lines Logseq hides on its own.
- A change to the setting shows on the next semantic tokens request, with no restart.

**Non-Goals:**

- Telling Neovim to ask for tokens again when `logseq/config.edn` changes. The server sends no `workspace/semanticTokens/refresh`; Neovim asks again when the buffer changes or is opened.
- Hiding the lines; [PR #850](https://github.com/codekiln/logseq-gardener/pull/850) gives the reasons.

## Decisions

### Pass the keys in, and keep `syntax_tokens`

`syntax_tokens_hiding(&self, hidden: &[String])` takes the extra keys, and `syntax_tokens()` calls it with none. The server reads them from `GardenIndex::settings()`. Storing the settings in each document would copy them into every page and journal and need an update of each one when `config.edn` changes. Keeping `syntax_tokens` leaves its tests and callers as they are.

### Compare in lower case

Logseq's [`properties-hidden?`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L32-L37) lower-cases each key before it looks in the set. The index stores keys in lower case and `GardenSettings` lower-cases the setting, so `:Secret` in the setting hides `secret::` and `SECRET::`.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on a scratch garden whose `logseq/config.edn` writes `:block-hidden-properties #{:Secret}` and whose `pages/Notes.md` writes `- Pick [[Pear]]` with `secret:: 42`, `colour:: [[red]]` and `collapsed:: true` under it:

- `vim.inspect_pos` drew the `secret::` key and its value `42` with `@lsp.type.comment.markdown`, as it drew `collapsed:: true`.
- `colour` had `@lsp.type.property.markdown`, and `[[red]]` and `[[Pear]]` had `@lsp.type.class.markdown`.

The encode garden writes no `:block-hidden-properties`, so its tokens do not change. 50 requests for its largest page, `Person/Gergely Orosz/Pod/26/09 Design Engineering with Maggie Appleton`, answered in 0.98 ms at the median and 1.07 ms at the 95th percentile with 2,214 tokens, against 0.99 ms and 2,214 tokens for v0.0.87 by the loop's log.

## Risks / Trade-offs

- [A garden hides a key a reader still wants to see in Neovim, such as `public`] → Logseq hides it from that reader too, and the line stays in the buffer, so it can still be read and edited.

## Resolved Questions

### 1 - Does a key in `:block-hidden-properties` hide a page's first-block properties too?

Yes. The same `hidden-properties` set is used by `remove-built-in-properties` and `properties-hidden?` for every block, so the token applies to page properties and block properties alike, as it does for the built-in list.

## Open Questions

None.
