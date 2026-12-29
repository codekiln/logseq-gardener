## ADDED Requirements

### Requirement: Show a block reference as its block's text

In a buffer the `logseq_gardener` client is attached to, the plugin SHALL hide each block reference `((uuid))` that has the server's inlay hint right after it, together with one space or tab before the reference, using `conceal` extmarks, so the line shows the block's first line where the reference is written. When no space or tab comes before the reference, the plugin SHALL hide the reference alone and draw the hint with no padding before it. The plugin SHALL hide nothing inside `{{embed …}}`, and nothing for a reference that has no hint, such as a reference to a block no file holds. While inlay hints are off for the buffer, the plugin SHALL hide no reference. The buffer's text SHALL be unchanged, and Neovim SHALL show the reference as written on the cursor's line.

Logseq 0.10.15 draws a block reference as the referenced block's content ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L877-L885)), shows the raw text of a block while you edit it, and shows the id of a reference to a block it can't find with a warning ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L942-L945)). A block reference makes no page and the requirement decides no page that lsg knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

#### Scenario: A reference off the cursor's line

- **WHEN** LazyVim at 60 columns shows the line `- Kept ((66f1a2b0-0000-4000-8000-000000000002)) and some more words to wrap here.` of the fixture garden, with the cursor on another line
- **THEN** the screen shows `- Kept Store apart from` and no part of the uuid on that line

#### Scenario: A reference on the cursor's line

- **WHEN** the cursor moves onto that line
- **THEN** the screen shows `((66f1a2b0-0000-4000-8000-000000000002)) Store apart from`

#### Scenario: Inlay hints off

- **WHEN** inlay hints are turned off for the buffer with `vim.lsp.inlay_hint.enable(false, { bufnr = 0 })` and the cursor is on another line
- **THEN** the screen shows `((66f1a2b0-0000-4000-8000-000000000002))` on that line

#### Scenario: A broken reference

- **WHEN** a line holds `((66f1a2b0-0000-4000-8000-00000000dead))`, an id no block has, and the cursor is on another line
- **THEN** the screen shows the id on that line

#### Scenario: Where the hidden and the hint go

- **WHEN** `require("lsg.hints").place` gets a hint at the end of `see ((66f1a2b0-0000-4000-8000-000000000002))` and a hint at the end of `x,((66f1a2b0-0000-4000-8000-000000000002))`
- **THEN** it returns the first hint with padding before it and a range to hide that starts at the space after `see`, and the second hint with no padding before it and a range to hide that starts at `((`
