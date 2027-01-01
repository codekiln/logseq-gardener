## Context

The live view renders an open page from its buffer with `PreviewSite::render_text_with`. That call refuses text that holds only whitespace with `NotPrepared`, because Logseq 0.10.15 makes no page from such a file when it reads a graph. The live view then keeps the last drawing and shows the "after you save" notice, the path the requirement `Wait for a save when the garden must be prepared again` describes.

The browser's block requests find a block by the line of its bullet in the buffer's text: `own_lines`, `plan`, `insert`, `join` and the completion code all read that text. An empty buffer has no bullet, so each of them would answer `stale` even if the page were drawn.

Logseq 0.10.15 draws a page with no blocks as `dummy-block`: one bullet with the hint "Click here to edit...". Clicking it inserts the page's first block and opens its editor ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L113-L148), [`page-blocks-cp`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L167-L184)).

## Goals / Non-Goals

**Goals:**

- A buffer that holds only whitespace draws as a page with one empty block and Logseq's hint.
- Clicking the block opens the block editor, and typing, Enter, completion and the other editor keys write the page's first block to the buffer.
- The same holds whether the browser emptied the page or Neovim did.

**Non-Goals:**

- Changing what `lsg publish` or `lsg preview` make of an empty file on disk. Logseq reads no page from one, and the SDK keeps that rule.
- Keeping a saved empty page in the live view when no other page names it. After the save, the prepared garden has no page there, as Logseq's graph would not after a fresh read.

## Decisions

### Read an empty buffer as the text `-` in the live view, and diff against the real buffer

The live view gives every part that reads the page's text the one-line text `-` in place of a buffer that holds only whitespace: the render, the block text request, completion and the edit planner. `-` is one empty block, so the page draws with one bullet on line 1, and the planners find that block on line 1. An edit is planned on `-`, and the change sent to Neovim is the difference between the real buffer and the planned text, as every edit is today. The buffer therefore never holds the bare `-` unless the person leaves the block empty and the planner writes it.

A trailing newline in the buffer stays: `\n` reads as `-\n`.

Alternatives:

- Let the SDK render whitespace as an empty page. The SDK's rule matches what Logseq reads from disk, and `lsg preview` and `lsg publish` share it, so the live view's editor behavior stays in the live view.
- Teach each planner an empty page. Every planner would need the same special case, and a missed one would answer `stale`.

### Show Logseq's hint with the live view's stylesheet

The empty block's text is empty, so a person would see a bare bullet with nothing to click. The live view marks the outline of a page drawn this way, and `live.css` shows "Click here to edit..." in the block, dimmed, as Logseq's `opacity-70` does. The hint is not text of the page, so it never reaches the buffer or the block editor.

### Count Neovim's one empty line as an empty page when an edit settles

Removing every block plans the text `""`, but Neovim keeps one empty line, so the buffer reads `"\n"` and the edit settled as `stale` although it landed. The settle check now counts a buffer of one empty line as holding an edit that empties the page.

## Risks / Trade-offs

- [A page whose only block held page properties, such as `title::`] → Emptying it changes the page's properties, which `render_text` refuses with its own reason, so the notice still asks for a save. That is the existing rule for a change to page properties.
- [Saving the empty page] → The prepared garden then has no page at the route unless another page names it, and the browser shows what `lsg preview` shows for that route. Logseq's graph would also lose the page on its next full read.
