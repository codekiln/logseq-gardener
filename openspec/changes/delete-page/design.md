## Decision

`lsg lsp` deletes the page, and the editor that holds the page's buffer closes it. The server moves the file to `logseq/.recycle/` and edits `:favorites`, so every editor gets the same delete. lsg's Neovim plugin asks first, refuses a buffer with unsaved changes, runs the command, saves `logseq/config.edn` when the favorites changed, and closes the buffer. The live view asks in the browser, then sends the delete to the Neovim that holds the page, as Add to favorites does, so the buffer closes in the same step as the file goes.

## Context

Logseq 0.10.15's Delete page opens a dialog, "Are you sure you want to delete this page and its file?", with Cancel and Yes, Yes focused ([`page_menu.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page_menu.cljs#L22-L53)). `delete!` then removes the page's blocks, calls `delete-file!`, keeps the page when something still names it, takes it out of the favorites and goes to the home page ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L352-L385)). On the desktop app, the file's `unlink` moves it to `logseq/.recycle/`, named by its path in the graph with each `/` turned into `_` ([`handler.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/electron/electron/handler.cljs)). The menu leaves the item out on the Contents page.

## Goals / Non-Goals

**Goals:**

- A person deletes the page they are on, from Neovim or from the live view, and links to it stay.
- Nothing unsaved is lost, and the file can be taken back from `logseq/.recycle/`, as in Logseq.

**Non-Goals:**

- Deleting a page no buffer holds, such as from a picker. Logseq's item acts on the page shown.
- Closing the page's buffer in a second Neovim that shares the server. That Neovim warns that the file is gone, as Vim does for any file deleted under it.

## Decisions

- **Move the file, as Logseq does.** `logseq/.recycle/` keeps the file, so a mistaken delete can be undone by moving it back, and a dot folder is one `lsg` and Logseq never read. Deleting the file outright would differ from Logseq and lose it.
- **Refuse a buffer with unsaved changes.** The confirm asks about the page and its file, not about edits the file never got. Vim's `:bdelete` refuses such a buffer, so a Vim user expects the refusal and the fix: save or undo first.
- **`\D` for Delete.** `\d` is done, so the capital D names the bigger, destructive step, as `\F` and `\R` do. `:Lsg delete` is the command.
- **Ask with `vim.ui.select`.** The rule for a Logseq dialog is a picker through `vim.ui.select`. The prompt is Logseq's question, and the rows are Yes and Cancel, Yes first, as Logseq focuses Yes.
- **Go to the home page after.** Each window that showed the buffer opens the home page `\~` opens, as Logseq goes home.
- **The live view asks in the browser.** The person clicked there, so the question shows there, as Logseq's dialog does; Neovim then deletes without asking again.
- **Refuse the Contents page.** Logseq offers no Delete page there; the server refuses it and the live view hides the item.

## Risks / Trade-offs

- [The move fails, such as on a read-only folder] → The server answers with an error, changes nothing else, and the buffer stays.
- [Neovim no longer holds the page when the live view's item runs] → The view says the page is no longer open in Neovim, as for the other items.
