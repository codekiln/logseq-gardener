## Context

Logseq Desktop 0.10.15 adds a file of any type to a graph through a dialog, a drop or a paste, and each ends in `save-assets!` and `get-asset-file-link`:

- **`/Upload an asset`** opens the system's file dialog ([commands.cljs#L236-L240](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L236-L240)), and `upload-asset` inserts a link for each file picked, at the cursor ([editor.cljs#L1530-L1559](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1530-L1559)).
- **A drop** on a block that is not being edited adds each file and writes its link in a new block after the target ([block.cljs#L2686-L2713](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2686-L2713)). A drop while editing goes through the editor's paste.
- **A paste** of files copied in a file manager uploads each file on its own, at the cursor ([paste.cljs#L219-L228](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L219-L228)).

`save-assets!` copies each file into `assets/` as `<stem>_<ms>_<index><extension>`, with each space, `%` and `/` in the stem turned into `_` ([editor.cljs#L1405-L1419](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1405-L1419)). `get-asset-file-link` writes `![name](../assets/…)` for an image, audio, video or PDF file and `[name](../assets/…)` for any other ([assets.cljs#L117-L128](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/assets.cljs#L117-L128)). The SDK's `pasted_assets` module already gives that name and link for any file name, and `lsg.assetLink` answers with them for `:Lsg image`, which saves the clipboard's image itself.

A terminal has neither a file dialog nor a drop event. How a Neovim user can name a file instead:

- **A command line with file-name completion**, `:Lsg asset <path>`. The project's rule for a Logseq dialog names this or a picker. A picker of files would need a starting folder, and the file to add usually sits outside the garden, in a downloads folder, so completion from any typed path fits better.
- **A paste of the file's path.** Terminals such as kitty, Ghostty, WezTerm and GNOME Terminal deliver a dropped file as a bracketed paste of its path, and many file managers put a copied file's path or `file://` URI on the clipboard as text. img-clip.nvim, which LazyVim users install to drop an image into Markdown, wraps `vim.paste` for this, and by default only in Normal mode, so a path pasted while typing stays text ([plugin/img-clip.lua at 99848da](https://github.com/HakonHarnes/img-clip.nvim/blob/99848daf801789dbebe2192b475eb887d375002c/plugin/img-clip.lua), [README](https://github.com/HakonHarnes/img-clip.nvim/blob/99848daf801789dbebe2192b475eb887d375002c/README.md#L388-L396)). The plugin already wraps `vim.paste` for links and embeds, following markdown.nvim.

This change decides no page that `lsg` knows, offers, shows or publishes: it adds a file to `assets/`, which Logseq reads no page from, and writes a link to that file. The page cases of the Logseq parity rule do not apply.

## Goals / Non-Goals

**Goals:**

- Add any file to `assets/` under Logseq's name with Logseq's link, from the command line and from a drop.
- Keep the copy in `lsg lsp`, so every editor gets it.

**Non-Goals:**

- Reading files copied in a file manager straight from the clipboard, with `p` or `\i`, where the clipboard offers a file list and no path text. The terminal's paste covers file managers that offer the path as text; a clipboard reader for file lists is a follow-up issue.
- Honouring `:assets/alias-dirs` in `logseq/config.edn`, which sends some extensions to another folder. `lsg.assetLink` leaves it out too, and it is its own gap.

## Decisions

### A new command copies the file; `lsg.assetLink` stays as it is

`lsg.addAsset` takes the document and the source path, copies the file, and answers with the same `path`, `uri` and `link` as `lsg.assetLink`. The copy is a change to the garden, and the project's rule puts such changes in the server so every editor gets them. Extending `lsg.assetLink` with an optional source was the alternative; it would make one command either write or not write, depending on its argument, and `lsg.assetLink` must keep writing nothing, since the plugin saves the clipboard image with the clipboard tool. The server opens the copy with create-new, so a name that already exists is refused, and removes a partial copy when the copy fails.

### One file at a time, at the cursor

Each `:Lsg asset` or drop adds one file, index 0 in its name, and puts its link after the cursor, as `\i` puts an image link. Logseq's paste also uploads each file on its own with index 0. A drop of several files reaches a terminal as one line of paths separated by spaces, which can't be split reliably when a name holds a space, so it pastes as text. Logseq's drop on a block that is not being edited writes the link in a new block; in Neovim the cursor's place is the natural target, as it is for Logseq's paste while editing.

### A paste counts as a file only when it is clearly one

The paste handler acts only in Normal mode, on one line, when the line, after trimming and removing one pair of quotes, is a `file://` URI or a path that starts with `/` or `~/`, and names an existing regular file. A relative path is left alone because a person pasting `README.md` into a page means the text. Terminals escape a space in a dropped path with a backslash, so when the line as written names no file, the handler tries it again with each backslash escape removed. A `file://` URI is decoded with `vim.uri_to_fname`, which undoes `%20`, where img-clip strips the prefix only. The handler sits in the existing `vim.paste` wrapper, ahead of the embed rule, and the `paste_link` option turns both off.

### `\U` for Upload an asset

`\U` types `:Lsg asset `, as `\p` types `:Lsg page `, so the path completes on the command line. U is the first letter of Logseq's own name for the command. `\u` is Unlinked references; the capital is free in the plugin and in LazyVim, whose keys use `<leader>`, not the local leader.

## Risks / Trade-offs

- [A person in Normal mode pastes the path of an existing file as text] → the file is copied instead. The rule needs an absolute path to an existing file, the copy and the link are one `u` and one file to delete, and `paste_link = false` turns it off.
- [A terminal that delivers a drop without bracketed paste] → Neovim sees typed keys, not a paste, and nothing is added. `:Lsg asset` still works.
- [A large file, such as a video, takes a while to copy] → the server copies it while handling the request, so completion and diagnostics wait until the copy ends, as Logseq's own copy holds its editor. A copy on another thread can come later if it proves slow.
- [The person moves to another buffer before the copy ends] → the plugin says where the file went and gives its link, so the file is not left unlinked without a word.
- [A newer plugin with an older server] → the server lacks `lsg.addAsset`, and the plugin says the running `lsg` is too old for `asset`; a dropped path pastes as text.
