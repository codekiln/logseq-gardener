## Context

lsg's server already knows which link the cursor is on: go to definition, references, hover, rename, code actions and document highlight all start from the page or block the cursor names. In Neovim, a person who wants the link itself has only Vim's bracket objects: with the cursor on the page name, `yi[` copies `Page` and `ya[` copies `[Page]`, so the whole link takes `2ya[`, and a tag such as `#sweet` or `#[[multi word]]` has no object at all. LazyVim installs mini.ai, which maps `i` and `a` in operator-pending and visual mode and reads the next key as the object's name; it uses `il` and `al` for "the last object", as in `vil(`, and Neovim 0.13 adds `il` for the current line and `al` for the whole buffer.

## Goals / Non-Goals

**Goals:**

- A person selects, copies, changes or deletes a whole link or its page name with Vim's own operators.
- A person copies the link as a reference to paste into another block, as `\yr` copies a block's reference.
- A person who forgets the LSP keys still reaches every action on a link from one menu, and learns each key from it.
- The keys clash with nothing in LazyVim and have a mnemonic, per [the goals for work on lsg](https://github.com/codekiln/logseq-gardener/blob/main/.rulesync/rules/goals.md).

**Non-Goals:**

- A new server request. The issue asks for none unless one is missing, and `textDocument/documentHighlight` already returns each link's range.
- Searching for the next or last link, as mini.ai's `in` and `il` do for its own objects.

## Decisions

### The server finds the link, through `textDocument/documentHighlight`

The text objects, the copy key and the menu ask the server for the places in the buffer that name what the cursor names, and take the shortest one that holds the cursor. That range is the same link go to definition opens, so a tag, a tag with spaces, a page-valued property, an alias and a link inside a code span behave as the server's other features do, with no second parser in Lua. In `{{embed ((id))}}` the server names the whole embed, and lsg narrows it to the reference inside. The request is synchronous with a one-second limit, because a text object must answer before the operator runs; on a local server it answers in a few milliseconds.

Alternative considered: a Lua pattern for `[[...]]`, `#tag` and `((...))`. It would disagree with the server on tags that end in punctuation, on nested links and on code spans.

### The text object is `r`, for reference

`ir` and `ar` take the page name or the whole link. Logseq calls `[[Page]]` a page reference and `((id))` a block reference, and `\yr` already copies a block reference, so **r**eference is the word a Logseq user knows. `l`, for link, is taken: mini.ai uses `il` and `al` for its "last" objects in LazyVim, and Neovim 0.13 adds `il` for the current line and `al` for the whole buffer. mini.ai defines no `r` object, so a buffer-local `ir` hides none of mini.ai's objects, and `yi(` still reaches mini.ai; `mise run nvim:lazyvim-check` checks both.

Alternatives considered:

- `iL` and `aL`, which mini.ai's own help suggests for "last" when `l` is taken. A capital letter costs a Shift for an object a person types often.
- Registering `r` in mini.ai's `custom_textobjects`. It would add mini.ai's "next" and "last" searches, but only for people who use mini.ai, and plain Neovim would need the same object anyway.

### `\yl` copies the link as a reference

`\yl`, for **y**ank **l**ink, sits beside `\yr` and `\ye` in the group at `\y`, which this change renames from `copy block` to `copy`. A tag copies as `[[tag]]`, because a person pastes a reference to the page, and `#` would make the pasted text a tag. `[label]([[Page]])` copies as the `[[Page]]` inside its parentheses. A block's own `id::` value copies as `((id))`, because the server marks it as the block's declaration and the value names the block. A planning date such as `<2026-12-20 Sun>` names a journal but is not a reference, so `\yl` says that no link is under the cursor there.

### `\l` opens a menu that shows each action's own key

`\l`, for **l**ink, opens a menu of what a person can do with the link: open it, list its references, show its hover and the page's hierarchy, rename the page, copy its reference with `\yl`, and run each code action the server offers on the link, such as creating a page that has no file. lsg draws the menu with `vim.ui.select`, which LazyVim shows in its own picker. Each entry shows its key, so a person who opens the menu a few times learns the keys and stops needing it. The menu shows the keys a person can press in their setup. When LazyVim is loaded, they are LazyVim's: `gd`, `gr`, `K`, `<leader>cr` and `<leader>ca`. Otherwise they are Neovim's defaults from `:help lsp-defaults`: `CTRL-]`, `grr`, `K`, `grn` and `gra`. The copy entry shows the key set for `copy_link`, with `<localleader>` written as the person's `maplocalleader`, and no key when `copy_link` is `false`. A which-key group would show the same keys but could not list the code actions, which depend on the link.

## Risks / Trade-offs

- [The text objects wait for the server] → On a slow or busy server, `yar` can take up to a second before it gives up; lsg's server answers this request from its index without reading files.
- [A pause between `i` and `r`] → After `timeoutlen`, Neovim runs mini.ai's `i`, which reads the `r`. mini.ai has no `r` object, so it passes `ir` on to lsg's mapping, and `yir` typed slowly still copies the page name.
- [The menu shows LazyVim's keys or Neovim's defaults] → A person who maps these requests to keys of their own sees LazyVim's or Neovim's keys in the menu, not theirs. Each entry still runs its action when chosen.
