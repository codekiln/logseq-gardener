## ADDED Requirements

### Requirement: Draw a page whose buffer holds no blocks

When the text of an open page holds only whitespace, the live view SHALL draw the page as if its text were one empty block, `-`, with the block on line 1, instead of keeping the last drawing and waiting for a save. The block SHALL show the hint "Click here to edit...", which is not part of the block's text, as Logseq 0.10.15 draws a page with no blocks as `dummy-block` ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L113-L148), [`page-blocks-cp`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L167-L184)).

Clicking the block SHALL open the block editor with empty text. `lsg lsp` SHALL answer the block text request, completion and each edit action on line 1 of such a page as if the page's text were `-`, followed by a newline when the buffer ends with one, and SHALL send the editor the difference between the buffer's real text and the planned text, as for any other edit.

This holds however the buffer was emptied, from the browser or in Neovim. It decides how one open page draws, not which pages `lsg` knows: the page stays a page of the prepared site, so the page cases of Logseq parity don't apply.

#### Scenario: Delete every block from the browser

- **WHEN** the page holds `- a\n- b\n`, the person selects every block and presses Backspace
- **THEN** the buffer holds no block, and the browser shows one empty block with the hint "Click here to edit..." and no notice

#### Scenario: Empty the buffer in Neovim

- **WHEN** the person runs `ggdG` in the page's buffer
- **THEN** the browser shows one empty block with the hint, and no notice

#### Scenario: Write the first block again

- **WHEN** the browser shows the empty page, the person clicks the block, types `pear` and presses Escape
- **THEN** the buffer holds `- pear`, unsaved, and the browser shows the block `pear`

#### Scenario: Enter in the empty block

- **WHEN** the person clicks the block, types `pear` and presses Enter
- **THEN** the buffer holds `- pear\n-`, and the editor opens on the new block
