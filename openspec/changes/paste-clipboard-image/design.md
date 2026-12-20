## Context

When a person pastes a screenshot into an open block in Logseq Desktop, Logseq saves the image in `assets/` and puts an image link at the cursor. [Issue #1298 · Paste an image from the clipboard into assets/ with a link, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/1298) asks for the same in LazyVim with `lsg`.

### What Logseq 0.10.15 writes

- `save-assets!` names the file from the pasted file's stem: each space, `%` and `/` becomes `_`, then it appends `_<Date.now()>_<index>`, collapses runs of `_`, and adds the extension ([editor.cljs#L1405-L1419](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1405-L1419)). The extension is the last one when Logseq supports it, and otherwise the "complete" extension that the `path-complete-extname` package gives, such as `.tar.gz` ([editor.cljs#L1425-L1431](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1425-L1431)).
- `ensure-assets-dir!` creates `assets/` at the graph root when it is missing ([editor.cljs#L1392-L1397](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1392-L1397)).
- `upload-asset` makes the path relative to the file of the block being edited, and `get-asset-file-link` writes `![name](path)` for an image, audio, video or PDF file and `[name](path)` for others, where `name` is the pasted file's own name ([editor.cljs#L1515-L1559](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1515-L1559), [assets.cljs#L117-L127](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/assets.cljs#L117-L127)). The format lists are in [config.cljs#L112-L168](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/config.cljs#L112-L168); the link test leaves out `mkv`, `wma` and `ogg`, which HTML5 can't play.
- A screenshot reaches Logseq as a file called `image.png`, so a paste into a journal gives `assets/image_1766246400000_0.png` and `![image.png](../assets/image_1766246400000_0.png)`.

### What img-clip.nvim does

[img-clip.nvim](https://github.com/HakonHarnes/img-clip.nvim) is the plugin LazyVim users install for pasting images; LazyVim ships no extra for it. At [99848da](https://github.com/HakonHarnes/img-clip.nvim/blob/99848daf80/lua/img-clip/clipboard.lua) it picks a clipboard tool in this order: `powershell.exe` on Windows and WSL, `pngpaste` on macOS, `wl-paste` when `WAYLAND_DISPLAY` is set, and `xclip` when `DISPLAY` is set. It checks for an image with `wl-paste --list-types` or `xclip ... -t TARGETS -o`, and saves with `wl-paste --type image/png`, `xclip -selection clipboard -o -t image/png` or `pngpaste -`. Its own defaults for names and links differ from Logseq's: a timestamp name, a prompt and a URL-encoded path.

## Goals / Non-Goals

**Goals:**

- One key in a Logseq graph buffer saves the clipboard's image where Logseq would and puts in the link Logseq would, with nothing configured beyond the plugin's install spec.
- A graph edited from both editors holds files and links of the same shape whichever editor pasted.
- Another editor that runs `lsg lsp` can build the same feature from the server command alone.

**Non-Goals:**

- Name the file after the current page, such as `assets/Recipes_<ms>_0.png`. It is useful in a folder listing, but it departs from Logseq, so it comes later as a setting that is off by default.
- Upload the image to object storage such as Backblaze B2, or track it with DVC, for gardens that keep binaries out of git. Also a later setting.
- Prompt for a file name or a link label, as img-clip does. Also a later setting.
- Honour `:assets/alias-dirs`, which sends some extensions to another folder with an `@alias/` link.
- Paste on WSL, which needs a Windows path for PowerShell. img-clip handles it; `lsg` can follow once someone on WSL asks.

## Decisions

### The server names the file and the link; the plugin reads the clipboard

`lsg.assetLink` takes the document's URI and the pasted file's name and answers with `path`, `uri` and `link`. The server computes the file name and the link in Rust, so every editor that runs `lsg lsp` gets the same answer. That follows the row for an action that writes to the file in `.rulesync/rules/logseq-to-lazyvim.md`, which [PR #1303 · docs(rules): add a rule for turning a Logseq feature into idiomatic LazyVim](https://github.com/codekiln/logseq-gardener/pull/1303) adds. The server writes nothing: an LSP command carries JSON text, and sending the image through it would mean encoding it as base64 for no gain, since the editor runs on the same machine as the clipboard.

The plugin reads the clipboard, because the clipboard belongs to the editor's machine and session, and the operating-system integration row of `.rulesync/rules/logseq-to-lazyvim.md` says to follow the plugin LazyVim users already use for that integration. `lua/lsg/clipboard.lua` uses img-clip's tools, order and commands, credited in a comment and in `THIRD_PARTY_NOTICES.md`.

Alternatives:

- Depend on img-clip.nvim and configure it from `lsg`'s plugin. img-clip's `file_name`, `dir_path` and `template` options can be functions, so it could produce Logseq's name and link. But a user without img-clip would get no key, and a user with img-clip would find `lsg` changing its settings for Markdown files. `lsg` adds a small module instead and keeps img-clip's commands.
- Compute the name and link in Lua. Simpler to start, but another editor would have to write them again.

### Run the tools without a shell

img-clip builds shell strings such as `wl-paste --type image/png > "path"`. The plugin runs each tool with `vim.system` and an argument list, and writes the tool's output to the file in binary mode, so a garden path with a quote or a space needs no escaping. PowerShell on Windows saves straight to the path with `Clipboard::GetImage().Save(path)`, with the path passed as a PowerShell string literal.

### The key is `<localleader>i`, with the subcommand `:Lsg image`

`i` stands for image. `<localleader>p` already types `:Lsg page `, and img-clip's suggested `<leader>p` is taken by LazyVim's yanky extra. `\i` meets no key of LazyVim or its `lang.markdown` extra; `mise run nvim:lazyvim-check` checks that. The which-key name is `Paste clipboard image`, so a search for "paste" or "image" in LazyVim's keymap picker finds it.

### The link goes after the cursor, as `p` puts text

In Logseq the cursor is a caret between characters; in Neovim's normal mode it sits on a character. The plugin puts the link after the cursor character, as `p` does, and leaves the cursor on the link's last character, so `a` then continues typing after it. On an empty line the link becomes the line.

### The plugin tells the server the pasted file is `image.png`

Every clipboard tool above gives PNG data with no file name. Logseq Desktop receives a pasted screenshot as a file named `image.png`, so the plugin sends that name and the server names the file as Logseq would. `lsg.assetLink` takes any name, so a later drag-and-drop or file paste can send the real one.

## Risks / Trade-offs

- [Two pastes in the same millisecond would get the same name] → The server answers with the current time each call, and a person can't press the key twice in a millisecond. Logseq has the same limit.
- [A clipboard tool that is installed but has no image gives a confusing error] → The plugin checks for an image first and says "The clipboard holds no image."
- [A stand-in clipboard in the tests may hide a real tool's behaviour] → The stand-in is a script that answers the same arguments as `wl-paste`. The first paste with a real clipboard tool will be codekiln's own, after the release, since codekiln gives feedback on released work; a problem found then goes in a new issue. `xclip`, `pngpaste` and PowerShell stay untried until someone pastes on X11, macOS or Windows.
