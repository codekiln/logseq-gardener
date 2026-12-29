## Context

`\ja` opens the Journals view that [PR #1654 · show recent journals one after another with \ja](https://github.com/codekiln/logseq-gardener/pull/1654) built: a read-only buffer, drawn by `lua/lsg/journals.lua` from the server's `lsg.recentJournals`, with today's journal and the ones before it, each followed by its linked references. Logseq 0.10.15 lets the person edit each journal there and saves as they type ([`journal.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/journal.cljs#L26-L93)). Neovim keeps one file per buffer, so the question in [Issue #1655 · Edit journals in place in the Journals view, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/1655) is how one view saves into several files in a way a LazyVim user already knows.

The options weighed:

- **One buffer that writes back on `:w`.** LazyVim ships grug-far.nvim for search and replace, where you edit result lines and sync them back to their files; oil.nvim, a common LazyVim choice, edits a folder as a buffer and applies the changes on `:w`. Neovim's `buftype=acwrite` exists for this: `:w` runs a `BufWriteCmd` that the plugin owns. The view scrolls as one list, as Logseq's does.
- **A stack of splits, one per journal.** Each journal stays a real file buffer, so every `lsg` feature works unchanged. But three to ten splits don't scroll as one list, and loading more journals would open more windows, which is unlike anything LazyVim does.
- **Keep the view read-only.** `<CR>` already opens the journal. This leaves the gap open.

The first option fits best. The server already answers completion from the text of an open buffer that has no file, and keeps that text without adding it to the graph's index (`crates/logseq-gardener-lsp/src/features/sync.rs`, `completion.rs`), so attaching `lsg lsp` to the view gives completion without adding the view's text to the graph.

## Goals / Non-Goals

**Goals:**

- Write a day's notes in the Journals view and save them with `:w`.
- Keep completion and the outline keys working in the view.
- Never overwrite a journal that changed elsewhere, and never lose an edit silently.

**Non-Goals:**

- Edit a linked reference in place. The view shows one line of each referencing block; [Issue #1657 · Show each linked reference's whole block in the Journals view, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/1657) shows the whole block first, and editing it can follow.
- Save as you type, as Logseq does. LazyVim users save with `:w`, and LazyVim's auto-save plugins work on the view as on any buffer.

## Decisions

**The view is an `acwrite` buffer.** `:w` runs the view's `BufWriteCmd`, as grug-far.nvim and oil.nvim do. Each journal's lines sit between its title and its first line after them. Extmarks on those two lines follow the person's edits, so the view knows each journal's lines however many lines are added or removed.

**Titles and references are checked, not locked.** Neovim cannot make part of a buffer read-only. At `:w`, the view compares each title and the lines after each journal with what it drew. A difference means an edit landed outside a journal, so the view writes nothing and names the first changed line; the person moves the text or undoes it. Writing the journals and dropping the other edit would lose text without saying so.

**Each journal saves through its own buffer.** The view loads the journal's file into a buffer, checks that the buffer still holds the text the view drew, replaces its lines and runs `:write ++p` in it, so `lsg lsp` sees the save, the folder is created when needed, and LazyVim's format-on-save runs as it would in the journal. A buffer the view loaded only to save is closed again. When any journal changed since the view drew it, nothing is written, so a conflict never leaves some journals saved and others not.

**Unsaved edits hold the view still.** While the view has unsaved changes, coming back to it doesn't draw it again and reaching its end doesn't load more journals, because drawing again would replace the edits. After `:w` the view draws again from the files and loads more as before.

**`lsg lsp` attaches by hand.** Neovim's `vim.lsp.enable` skips a buffer with a `buftype`, so the view calls `vim.lsp.buf_attach_client` with the client it asks for journals, and the outline keys attach as they do in a page. The server answers completion from an open buffer's text, but hover and go to definition look a document up by its file, so they answer nothing in the view. LazyVim sets its `gd` about 100 ms after the server attaches, so the view sets its own `<CR>`, `gd`, `]j` and `[j` again after that and each time you come back to it, and they keep opening and moving between journals. [Issue #1756 · Answer hover and go to definition in a buffer that has no file, such as the Journals view](https://github.com/codekiln/logseq-gardener/issues/1756) would let `gd` and `K` act on the link under the cursor instead. LazyVim's format-on-save is off for the view itself, since each journal is formatted as it is written.

## Risks / Trade-offs

- [A journal file changed on disk by another program after the view drew it] → At `:w` the view compares the journal's buffer with what it drew, and a buffer with no unsaved change also with its file, so the change is found and nothing is written. A buffer with unsaved changes whose file also changed on disk is left to Neovim's own warning when it writes.
- [A save that fails partway, such as on a file you can't write] → The journals saved before it count as saved in the view, the failed journal's buffer is put back, and the edit stays in the view, so the next `:w` saves the rest.
- [A journal created from the view] → It gets no journal template, where `\jj` writes one into today's empty journal. Typing under the view's `-` already starts the day's notes, and the template can follow if codekiln wants it.
- [A key from `lsg` that runs a server command on the view, such as `\t` to change a task] → The server holds the view's text as an open buffer and answers with edits to the view, which `:w` then saves. A command that needs a file answers with an error message, as it does in a new buffer with no file.
- [A journal's text that starts a line with `# `] → The view finds journals by extmarks, not by the `# ` prefix, so such a line is ordinary text in its journal.
