## Context

Logseq 0.10.15 reads two settings for its note folders, `:pages-directory` and `:journals-directory`, and falls back to `pages` and `journals` ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/config.cljs#L319-L329)). It uses them where it creates files and where its watcher and sync decide whether a changed file is a note. Its parser does not read them: it decides that a page is a journal when the page's title reads as a date, wherever the file is, and it keeps two fixed spellings, `journals/` for parse order and `pages/contents.` for the Contents page.

`lsg` names the folders as fixed strings in each place below. Each one changes in this design.

| Where | What it does with the folders |
|---|---|
| Garden loader (`garden.rs`) | requires one of them, marks files in `journals/` as journals, exempts both from the git filter, prefers their pages in title collisions |
| Index (`index/mod.rs`) | reads only the two folders, marks journals, holds paths beneath them, refreshes folders |
| File names (`file_names.rs`) | builds `pages/<name>.md` and `journals/<date>.md` for new notes |
| Journal paths (`index/definition.rs`) | reads a date only from a file directly in `journals/` |
| Page titles (`page_titles.rs`) | refuses a page path beneath `journals/` |
| Git dates (`git_dates.rs`) | asks git for dates of files beneath the two folders |
| Server watchers (`watch.rs`), preview (`preview.rs`) | watch the two folders |
| Plugin (`lua/lsg/title.lua`, `commands.lua`) | treats a buffer in a `journals` folder as a journal until the server answers |

## Goals / Non-Goals

**Goals:**
- A garden that sets either key works in Neovim and in `lsg build` as it does in Logseq: its notes are found, and new notes go where Logseq puts them.

**Non-Goals:**
- Treat a page whose title reads as a date as a journal wherever its file is, as Logseq's parser does. `lsg` keeps journals to the journals folder; this is a separate gap.
- `:whiteboards-directory`; `lsg` reads no whiteboards.

## Decisions

**One `NoteFolders` value, read with the other settings.** `GardenSettings` gains a `note_folders` field parsed from the same `config.edn` text, with diagnostics for unusable values. The garden loader, which reads only `:hidden` today, reads `NoteFolders` from the root the same way. A separate reader per caller was the alternative; it would let two capabilities disagree after an edit to `config.edn`.

**Folders are relative paths, possibly nested.** Logseq joins the value to the graph root as text, so `"notes/pages"` works there. `lsg` accepts nested folders and compares paths by component. Values that escape the root or name a hidden folder fall back to the default with a diagnostic, because `lsg` never reads outside the root or into hidden folders.

**Kind follows the configured folder.** A file beneath the journals folder is a journal; every other file is a page. When the journals folder is `daily`, a stray `journals/` folder is an ordinary folder, as it is to Logseq's watcher. `page_title` stops refusing paths beneath `journals/`, since the kind already says whether a document is a journal.

**Keep Logseq's fixed spellings.** Parse order by `journals/` and the `pages/contents.` title stay as they are, matching Logseq's parser.

**Watchers follow a config change.** When `config.edn` changes and the folders differ, the server registers its watchers again (or restarts its own watcher) for the new folders, so a person who edits the setting needs no restart.

**The plugin's early title asks no folder.** Before the server answers, `lua/lsg/title.lua` guesses a title from the buffer's file. It treats a file name in the default journal file format, such as `2026_01_02`, as a journal in any folder, which matches Logseq's parser and needs no settings in Lua.

## Risks / Trade-offs

- [A garden whose journals folder is also its pages folder] → every file there is a journal, where Logseq would make the files without a date pages. Such a layout is rare; a test records the behavior.
- [Folder changes leave old documents in memory] → the server already reads the whole garden again when `config.edn` changes, so documents from the old folders drop out.
