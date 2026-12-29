## Context

Logseq 0.10.15 shows an image in place of a Markdown link that starts with `!`. For a link into `assets/`, it joins the link to the graph's folder after dropping a leading `../` or `/`, so `../assets/a.png` and `assets/a.png` both name `<graph>/assets/a.png`. Dragging the image's edge saves its size after the link as `{:width 300}`.

[Turn a Logseq feature into idiomatic LazyVim](../../../.claude/rules/logseq-to-lazyvim.md) says an operating-system integration uses the approach of the plugin LazyVim users already use. LazyVim installs [snacks.nvim](https://github.com/folke/snacks.nvim), whose [image module](https://github.com/folke/snacks.nvim/blob/main/docs/image.md) draws images inline in Markdown with the kitty graphics protocol, in kitty, Ghostty, WezTerm and tmux, where it turns on passthrough itself. LazyVim leaves the module off, so a LazyVim user sees image links as text unless they turn it on.

The module finds an image relative to the buffer's file and Neovim's working folder, which works for `../assets/a.png` in a page or journal. It fails in the Journals view, whose buffer is named `lsg://journals<root>`, and for `assets/a.png` written without `../` when Neovim's working folder isn't the graph's folder.

## Goals / Non-Goals

**Goals:**

- A LazyVim user sees linked images in a graph buffer with no setup, in a terminal that draws images.
- Image links find the same file Logseq shows, in pages, journals and the Journals view.
- A reader in a terminal that can't draw images learns why from `:checkhealth lsg`.

**Non-Goals:**

- Resizing an image or reading the size Logseq saved in `{:width 300}`: snacks.nvim fits each image in its own `doc.max_width` and `doc.max_height`. [Issue #1828](https://github.com/codekiln/logseq-gardener/issues/1828) tracks it.
- Drawing images in a terminal without the kitty graphics protocol, such as macOS Terminal: lsg adds no image code of its own.
- A bare `https://…/a.png` URL without `![]()`, which Logseq also shows as an image. snacks.nvim draws only image links.

## Decisions

- **Attach snacks.nvim's document view to each graph buffer** with `Snacks.image.doc.attach(buf)` when `lsg lsp` attaches. Turning on `image` in the reader's snacks.nvim config would draw images in every Markdown file; attaching per buffer keeps the change to graph buffers. The call returns early when the reader set `image.enabled = false`, so their choice holds, and it guards against attaching twice when the reader already turned the module on.
- **Find `assets/` links through snacks.nvim's `resolve` hook.** The plugin wraps `Snacks.image.config.resolve`: for a file in a graph, including the Journals view's `lsg://journals<root>`, a link matching Logseq's asset rule becomes `<root>/assets/…`. Every other file and link goes to the reader's own `resolve`, or to snacks.nvim's search. Alternatives: renaming the Journals view's buffer to a path under `journals/` would break the view's own write; a `resolve` of lsg's own that replaces the reader's would drop their setting.
- **An `images` option, on by default**, as the other display options are, with no key. Logseq has no switch for images, so a `Snacks.toggle` would add a key with nothing to match. A reader who wants images off sets `images = false`.
- **Credit snacks.nvim** in the module's header comment and in `:help lsg`.

## Risks / Trade-offs

- [snacks.nvim changes `Snacks.image.doc.attach` or `config.resolve`] → the module checks each before using it and draws nothing when one is missing; the headless test checks the calls lsg makes.
- [A link to a PDF or a video with `![]()`] → snacks.nvim draws its first page or frame, where Logseq shows a PDF as a link. This shows more than Logseq, and the link and `gx` still work.
- [Drawing the first image runs snacks.nvim's own setup, which also opens an image file, such as `photo.png`, in snacks.nvim's viewer] → this is what snacks.nvim does whenever it draws an image, and LazyVim users who turn the module on already see it. The viewer refuses `:w`, so the image file can't be changed by accident.
- [Formats other than PNG need ImageMagick] → `:checkhealth snacks` reports a missing `magick`; `:help lsg` says so.
