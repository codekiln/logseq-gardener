## Decision

`host.renamePage(oldName, newName)` sends the name to `POST /_lsg/live/rename`, the route the live view's title uses. `lsg lsp` finds the page as `host.getPage` does, plans the rename as `textDocument/rename` does, and sends it to Neovim as one `workspace/applyEdit` with no question, as Logseq's `renamePage` asks none. The Neovim whose buffer holds the page's file applies it, or else the Neovim that opened the live view last. The browser goes to the new address of the page it shows only when the rename takes that page's address away.

## Context

Logseq 0.10.15 exports `rename_page` as `page-handler/rename!` itself ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L578-L579)). `rename!` ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs)) trims both names and:

- with an empty new name, shows the error "Please use a valid name, empty name is not allowed!" and changes nothing;
- with the same name, changes nothing;
- with the name of another page, runs `merge-pages!`, which then goes to that page;
- otherwise renames the page and its namespace children and every reference, and goes to the renamed page.

It renames a page with no file too: the page is its name in the database, and the rename changes the references.

[Issue #2522](https://github.com/codekiln/logseq-gardener/issues/2522) built the route for the page the view shows: it plans the rename with `plan_page`, sends the edit to the Neovim that holds the page, waits for Neovim's answer, and names the address of the page to go to.

## Goals / Non-Goals

**Goals:**

- A plugin renames any page, with a file or not, and ends with the same files and links as after `<leader>cr` on that page.
- The rename reaches every file whose links change, open in Neovim or not.

**Non-Goals:**

- Renaming an alias's own page. Logseq keeps an alias as a page of its own and renames that page; `lsg` has no such page, so the call refuses an alias and names the page to rename instead.

## Decisions

- **No question before a merge.** Logseq's `renamePage` merges with no question, and a plugin that renames many pages can't stop for one. A merge keeps every block of both pages in the other page's file. The text edits stay unsaved until `:wa`, though the renamed page's file is deleted at once, as after `<leader>cr`. The issue compared this with an edit that only removes lines, but the host asks the person nothing there either: it waits for Neovim's next change to tell whether the edit applied. A rename doesn't need that wait, because Neovim answers `workspace/applyEdit` once it has renamed the files.
- **Neovim applies the rename to files no buffer holds.** Neovim's `workspace/applyEdit` loads each file the edit names into a buffer, edits it and renames it, as it does after `<leader>cr` in one buffer. So any Neovim connected to the garden can carry out the rename. The Neovim that holds the page's file applies it, so the buffer the person edits is renamed in place; otherwise the Neovim that opened the live view last, the one the person reads the browser from. An edit to a page another Neovim holds with unsaved changes is refused, as for `<leader>cr`. Alternative: refuse a page no buffer holds, as the title route does. That would refuse every call for a page no Neovim has open.
- **The browser goes only when the shown page's address is gone.** Logseq goes to each renamed page. The live view reloads the page to go to another, which would stop a plugin renaming many pages after the first. When the rename gives the shown page's file a new name, because the plugin renamed that page or its namespace parent, or merges the page into another, the browser goes to the page's new address.
- **The page is found as `host.getPage` finds it.** A name that finds no page refuses, as Logseq's `rename!` does nothing for one. A name that reaches a page with a file only through an alias refuses, as the Non-Goals say.
- **One route for the title and the plugin.** The body's `page` field marks a plugin's call. Both share `planned` and the code that sends the edit and waits for Neovim, so a fix reaches both.

## Risks / Trade-offs

- [A rename touches files no buffer holds, and Neovim leaves them loaded and unsaved] → The same happens after `<leader>cr`; `:wa` saves them.
- [No Neovim is connected] → The call settles `refused` and logs that it needs Neovim.
