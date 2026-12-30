## Context

Logseq 0.10.15 has no "move to page" command. A person drags a block's bullet onto a block of another page, usually one open in the right sidebar, and Logseq moves the block with its children and keeps its `id::` ([`dnd.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/dnd.cljs#L11-L58)). Neovim has no drag, so the move needs a key and a way to name the page.

`lsg lsp` already moves blocks between pages in two places. The "Turn into page" code action (`index/block_pages.rs`) moves a block's children to a page named after the block, and a rename that merges two pages (`index/rename.rs`) adds one page's blocks to the end of the other. Both add text to the end of a page with `append`, and "Turn into page" replaces an empty last bullet first.

## Goals / Non-Goals

**Goals:**

- One key moves the block under the cursor, or the selected blocks, with their children, to a page the person names, existing or new.
- The blocks keep every line of their text, so `id::`, properties and a flashcard's `card-` lines go with them.
- The edit lives in `lsg lsp`, so every editor that runs the command gets it.

**Non-Goals:**

- Choosing where on the receiving page the blocks go, as a drop onto a particular block does in Logseq. The blocks go to the end of the page, the place a person most often wants when splitting a page, and `Alt-k` and `Alt-j` move them from there.
- Moving a block within one page, which `Alt-k`, `Alt-j`, `Tab` and `Shift-Tab` already do.

## Decisions

### A server command, `lsg.moveBlocks`, plans the move in the index

Following [Turn a Logseq feature into idiomatic LazyVim](../../../.rulesync/rules/logseq-to-lazyvim.md), an action that writes files is a server command. The index plans the move as `GardenIndex::move_blocks`, which reuses the helpers of "Turn into page": `at_top_level` takes the block's indentation off each line, and `at_end` adds the text to the end of the receiving page, in place of an empty last bullet. The page name goes through `page_id` and `new_page_path`, so a title, an alias, a journal title and a new name lead to the same file that `[[` and "Turn into page" lead to.

A code action was the alternative. A code action has no argument, so it cannot take the page name; the command can.

### The command line names the page, as `:Lsg page` does

The issue proposed a snacks picker through `vim.ui.select`. `vim.ui.select` picks only from a list, so it cannot take the name of a page that doesn't exist yet, and a new page is the common case when splitting a page. `\p` already opens a page by typing `:Lsg page ` on the command line, where blink.cmp completes page names from `lsg.pageNames`. `\m` does the same with `:Lsg move `, so a person who knows `\p` already knows how to name the page, and a new name needs no extra step. The rule's table allows either a picker or "a command line with completion" for a dialog.

`m` stands for move. LazyVim and its Markdown extra map nothing at `<localleader>m`, and Vim's own `m` sets a mark without the leader, so the key has no clash.

### The move leaves both pages unsaved

Logseq saves both pages as soon as the drop happens. In Neovim, the rename with `<Space>cr` that the same book lesson uses changes pages without saving them, and `:wall` saves them. The move does the same, so a person can look at both pages, undo either half with `u`, and save with the `:wall` they already type after a rename. Saving from the plugin would also write any other unsaved edit in the source page, which the person did not ask for.

### A selection moves its top blocks

For a range, the moved blocks are the ones whose first line starts in the range and whose parent does not. A selection from a child of one block to the next top-level block moves the child and the top-level block, each with its children, and both arrive at the top level. This matches what Logseq's block selection takes when it cuts blocks of different depths.

## Risks / Trade-offs

- [The receiving page is open in a hidden buffer that stays unsaved after the move] → Neovim's title message names the page, and `:wall` saves every buffer; `:qa` warns about an unsaved buffer before it quits.
- [Moving every block off a page leaves it with no blocks, or only its page properties] → The page stays, as it does in Logseq after its last block is dragged away. The person can delete it.

## Open Questions

None.
