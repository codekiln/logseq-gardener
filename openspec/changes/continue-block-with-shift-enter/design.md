## Context

Logseq 0.10.15 keeps a block's extra lines in the same list item. In a file, a continuation line sits two spaces to the right of the block's `-`, so it lines up with the text. Enter in `lsg` runs `keys_to_open_below_block` and writes a bullet; plain Neovim Enter keeps only the current line's indent.

## Goals / Non-Goals

**Goals:** one key in insert mode that continues the block, and a fallback key for terminals that send Shift+Enter as Enter.

**Non-Goals:** a normal-mode key, because `o` already starts a block and `A` with `<S-CR>` covers the case; changing Enter.

## Decisions

- Map `<S-CR>` and `<M-CR>` in insert mode, buffer-local, with `expr = true`. Logseq's own key is Shift+Enter, and [Neovim reads it when the terminal supports "CSI u" or modifyOtherKeys](https://neovim.io/doc/user/tui.html#tui-modifyOtherKeys). Alt+Enter reaches Neovim in most terminals as `<M-CR>`, so it is the fallback. Neither key is mapped in LazyVim or its extras.
- The new line's indent is the indent of the line that holds the block's bullet, plus two spaces. The mapping finds that line with `outline()`, as `keys_to_open_below_block` does, and returns `<CR><C-u>` followed by the indent. `<C-u>` clears the indent Neovim copied.
- With the completion menu open, return the key itself so blink.cmp or Neovim handles it.
- In a code fence or above the first block, return plain `<CR>`.

## Risks / Trade-offs

- A terminal that sends Shift+Enter as Enter keeps starting a new block. The docs name `<M-CR>` for that case.

## Open Questions

None.
