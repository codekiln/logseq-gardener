## Decision

A click on the title in the live view turns the title into an input, as Logseq's does. When the person presses Enter or leaves the input, the browser asks `lsg lsp` what the new name would do, then asks Logseq's question in the browser. Yes sends the name to `lsg lsp`, which plans the rename as `textDocument/rename` does and asks the Neovim that holds the page to apply it with one `workspace/applyEdit`. Once Neovim answers, the browser goes to the renamed page.

## Context

Logseq 0.10.15's `page-title` opens `page-title-editor` on a click, unless the click holds Shift, the page is a journal, or the graph is published ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L312-L356)). The editor's `blur-fn` runs on Enter and when the input loses the focus ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L242-L311)):

- a name in double quotes loses the quotes;
- the same name closes the input and changes nothing;
- an empty name shows the warning "Illegal page name!" and puts the old name back in the input, which keeps the focus, not the message of `rename!`;
- otherwise a dialog asks "Page “New name” already exists, merge to it?" when both names are pages and differ in more than letter case, or "Do you really want to change the page name to “New name”?". Cancel puts the old name back in the input, as for an empty name, and Yes calls `rename!` ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L618-L650)), which goes to the renamed page.

Escape, on key up, puts the old name back and closes the input.

`lsg lsp`'s `textDocument/rename` already plans Logseq's rename, merge and namespace rules and refuses what it can't do, such as a name another page has as an alias. The live view already sends edits to Neovim, and its Delete page asks in the browser before it asks Neovim.

## Goals / Non-Goals

**Goals:**

- A person renames the page they are reading in the browser the way they would in Logseq, and ends with the same files and links as after `<leader>cr`.
- Nothing is written that Neovim doesn't hold: the edits land in Neovim's buffers, unsaved, as after `<leader>cr`.

**Non-Goals:**

- Renaming a page that no Neovim buffer holds, such as a page with no file. The view sends edits through the buffer that holds the page, so with no buffer it has nowhere to send them. The epic lists editing a page no Neovim has open as later work.
- Shift-click on the title, which opens the page in Logseq's right sidebar. The view has no sidebar.

## Decisions

- **The server says what the name would do before the question.** Only the index knows whether another page has the name, whether an alias takes it, or whether the rename is refused. The browser asks with `POST /_lsg/live/rename`, and the answer picks the merge question, the rename question, nothing for the same name, or a refusal to show. Asking the browser to guess would ask the wrong question for an alias or a name in another letter case.
- **One plan, two callers.** The route calls the same `plan_page` and `workspace_edit` as `textDocument/rename`, so a fix to the rename reaches both.
- **Send the edit to Neovim and wait for its answer.** Neovim answers `workspace/applyEdit` once it has renamed the file, so the browser goes to the new page only when the file is there. The view keeps the request until Neovim answers, the wait times out or the session ends, as it does for other edits.
- **The merge question also counts a page with no file.** Logseq asks "merge to it?" when the new name is any page, a page that only a link names included. The index answers whether a link names the new name, and the plan renames the links, which is the merge Logseq does for a page with no file.
- **A refusal keeps the input open with the old name**, with the server's reason in a warning, as Logseq does for a name it won't take.
- **A merge shows the page it merged into in Neovim**, as `<leader>cr` does, through the server's existing merge follow-up.
- **The question reuses Delete page's dialog.** The dialog takes its question as an argument, so the browser shows one dialog for both, with Cancel and Yes and the focus on Yes.

## Risks / Trade-offs

- [Neovim no longer holds the page when the person presses Enter] → The view says the page is no longer open in Neovim, as for the page items.
- [The view redraws the title while the input is open] → The input lives in the title's place, so a redraw that replaces the title closes it. A question the person already answered Yes still renames the page.
- [The view can't name the renamed page's address in time, such as in a large garden] → Neovim has renamed the page, so the view says so and asks the person to open the page again from Neovim.
