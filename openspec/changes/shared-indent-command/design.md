## Decision

Add `lsg.indentBlocks` to `lsg lsp`. It answers with the lines to replace, the cursor's new line and how far the blocks moved, and leaves the edit to the caller. The live view's Tab and Shift+Tab and the command call one Rust function. Neovim's `<Tab>` and `<S-Tab>` apply the command's answer with `nvim_buf_set_lines`, and the Lua copy of the rules goes. When the server can't answer, the key says why and leaves the page as it was.

## Context

[PR #2184 · add blocks with Enter and Tab in the live view](https://github.com/codekiln/logseq-gardener/pull/2184) gave the live view's block editor Tab and Shift+Tab, written in Rust in `live/blocks.rs` as a port of `indent_outdent_block` in `lua/lsg/outline.lua`. The two copies follow Logseq 0.10.15's `indent-outdent-blocks` ([core.cljs#L802-L853](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L802-L853)):

- Tab moves the block under the block above it at the same level, as its last child, and removes that block's `collapsed:: true` so it opens. With no block above at its level, nothing moves.
- Shift+Tab moves the block out of its parent. By default the block keeps its place and the blocks after it under the same parent become its children. With `:editor/logical-outdenting? true` in `logseq/config.edn`, the block moves after its parent's other children. A top-level block stays.
- The block's children move with it, and in Neovim a visual selection moves every selected block at the first block's level.

The copies already differ: the Lua takes a range of blocks and honors `expandtab`, and the Rust takes one block and always writes tabs. [Turn a Logseq feature into idiomatic LazyVim](../../../.claude/rules/logseq-to-lazyvim.md) says an action that writes to the file is a server command in `lsg lsp`.

`lsg lsp` reads the whole garden before it answers any request. A shared server that another Neovim started has already read it; a server that this Neovim starts answers once it has.

## Goals / Non-Goals

**Goals:**

- One implementation of indent and outdent, used by the browser and by Neovim, so a fix reaches both.
- Neovim's Tab keeps its behavior: one undo step for a count, `.` repeat, the visual selection following the blocks, completion asking again after the move, and the cursor staying on the same text.

**Non-Goals:**

- Move Alt+j and Alt+k, Enter and `o` to server commands the same way. Each is its own issue once this one shows the pattern works.

## Decisions

### The command answers with the edit, and the caller applies it

`workspace/applyEdit` reaches Neovim after the key has returned, so a count, `undojoin`, `.` and the visual selection would each need to wait for an edit that comes later. An answer that holds the lines lets Neovim apply them during the key, as the Lua does today. The live view already sends its own edit and waits for Neovim to apply it; it calls the Rust function directly.

The argument holds `textDocument`, then `position` for one block or `range` for the blocks from the range's first line to its last, then `indent` (`true` for Tab), and optionally `options` with `tabSize` and `insertSpaces`, LSP's formatting options. Only the lines of the position and range matter. Without `options` the server indents with a tab, as Logseq does; Neovim sends `insertSpaces` from `expandtab`, which lsg turns off in a Logseq graph buffer, so a person who turns it back on keeps spaces.

The answer is `null` when the first line is in no block or in a code fence, so the key keeps its own meaning there. Otherwise it holds `start` and `end`, the first line it replaces and the line after the last, counted from 0; `lines`, the new text of those lines; `line`, the line the given position's line moves to; and `moved`, the number of lines the first block moved by. A block that has nowhere to go gives the same lines back.

The server reads `:editor/logical-outdenting?` from the garden's settings, as the live view does. Neovim no longer reads `logseq/config.edn` for it.

### One Rust function takes a range of lines

The function takes the page's lines, the first and last line of the range, the direction, and the indent unit, and returns the new lines, the cursor's line and `moved`. It finds the block that holds the first line, then every following block at the same level, under the same parent, whose first line is at or above the last line, as the Lua does. The live view calls it with one block's first line and a tab.

### When the server can't answer, Tab says why and changes nothing

A line above the first block or in a code fence keeps the key's own meaning without asking the server; Neovim's outline already tells it that. For a line in a block, Neovim waits up to a second for the buffer's client to attach, since a page opened a moment ago gets its client just after, and then up to a second for the answer. With no `lsg lsp` attached, with a server too old to offer the command, or with no answer in time, as while the server first reads a large garden, the key shows one notice saying which and leaves the page as it was. A count stops at the first failure, so it waits once. Sending the key's own meaning instead would type a tab character into the block in insert mode, which changes the outline in a way the person did not ask for. Keeping the Lua as a fallback would keep the two copies this change removes.

## Risks / Trade-offs

- [Tab waits for a round trip to the server on every press] → The server answers from the open document's text, with no index lookup, so the answer does not wait on the garden's index. On 2026-12-31, on a copy of logseq-encode-garden in LazyVim, Tab and Shift+Tab on a journal page took about 2 ms each once the server had read the garden.
- [Tab does nothing for the first seconds after the first Neovim starts the server on a large garden] → In the same trial the server took about 3 seconds to read logseq-encode-garden, and a Tab in that time showed the notice and left the page as it was. The notice says the server is still reading the garden; Tab works once it has read it. A shared server that another Neovim started has no such wait.
- [The plugin from a newer checkout meets an older `lsg`] → The notice says to update `lsg`, as other keys that need a newer server do.
