## Context

`gr` lists every place in the garden that names the page, block or property key under the cursor, through `GardenIndex::subject_at` and `GardenIndex::references` in `references.rs`. LazyVim turns on Snacks words, which asks for `textDocument/documentHighlight` when the cursor rests and maps `]]` and `[[` to the next and previous highlight in a buffer whose server offers it ([`lsp/init.lua`](https://github.com/LazyVim/LazyVim/blob/main/lua/lazyvim/plugins/lsp/init.lua), [`words.lua`](https://github.com/folke/snacks.nvim/blob/main/lua/snacks/words.lua)). `lsg lsp` offers no highlights, so neither happens in a garden page.

## Goals / Non-Goals

**Goals:**

- With the cursor on a link, tag, embed, block reference, property key or planning date, the other places in the page that name the same thing are highlighted, and `]]` and `[[` move between them.

**Non-Goals:**

- Highlights in plain text. `gr` there lists the links to the page you are in, which are in other files.
- Highlights on a `{{query …}}` or a `#+BEGIN_QUERY` block, whose matches are blocks, not names.

## Decisions

### Scan only the open document

`highlights` reads the subject with `named_subject_at` and then walks the occurrences and planning dates of the one document, resolving each page name with `page_id`. `references` walks the whole garden and would then be filtered to one file. Highlights are asked for each time the cursor rests, so the cost should follow the size of the page, not of the garden.

### The same subjects as find references

The subjects and their names are those `references` uses: a page by its title, an alias or, for a journal, a date in any format, with the planning dates of a journal's day; a block by its references and embeds; a property key by each line that writes it. A highlight list then holds what `gr` would show for that file.

### Write for the places that give the name

LSP has the kinds `Text`, `Read` and `Write`. The page's own `alias::` names and the `id::` value of the block Logseq gives the id are the places `references` lists as declarations; they get `Write`, and the other places `Read`. Neovim colours them with `LspReferenceWrite` and `LspReferenceRead`. The start of a page's file, which `references` also lists as a declaration, is not a name in the text and is left out.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on a scratch garden where `pages/Pear.md` writes `alias:: Pyrus` and a block id, and `pages/Notes.md` writes `[[Pear]] and #pyrus and ((id))`, a second `[[Pear]]`, two `type::` lines, `SCHEDULED: <2026-12-04 Fri>` and `[[Dec 4th, 2026]]`:

- `documentHighlightProvider` was true, and the buffer had LazyVim's `]]` "Next Reference" and `[[` "Prev Reference" maps.
- At `[[Pear]]` the answer marked both `[[Pear]]` links and `#pyrus`; at the block reference, that reference; at `type::`, both keys; at the date, the date and `[[Dec 4th, 2026]]`; in plain text, nothing.
- After the cursor moved onto `[[Pear]]`, Snacks words drew three `LspReferenceRead` marks, and `Snacks.words.jump(1)` moved the cursor to `#pyrus`.

The dotfiles need no change.

On the encode garden, 50 requests at a link on the 427-link page `Person/Gergely Orosz/Pod/26/09 Design Engineering with Maggie Appleton` answered 211 highlights in 0.62 ms at the median and 0.79 ms at the 95th percentile.

## Risks / Trade-offs

- [LazyVim's `]]` and `[[` take the place of the maps of Neovim's Markdown plugin, which jump to the next or previous heading, in garden buffers] → LazyVim makes the same trade in every buffer whose server offers highlights, and the reader can still move by heading with document symbols.

## Resolved Questions

### 1 - Should plain text highlight the links to the page you are in?

No. Those links are in other files, so a highlight list for this file would usually be empty, and the cursor in text would light up nothing useful.

## Open Questions

None.
