## Context

**Decision:** render a page whose block ids changed from its own text, and let the render read other open buffers' blocks for its references and embeds. Prepare the garden again only when a new id collides with one the prepared garden already knows.

The live view draws an unsaved buffer with `PreviewSite::render_text`, which renders one page against the prepared garden and answers `PrepareAgain` when the edit changes something other pages depend on. `BlockIds` is one of those answers: any change to the page's `id::` values sends the page back to its file until `:w`. Choosing a block after `((` writes a new `id::`, so every new reference hits it. And `render_text` reads every other page as prepared, so a reference to an id that only another buffer holds draws as `((uuid))`.

Logseq 0.10.15 has no files in the loop: choosing a block writes its id to the database (`set-blocks-id!` in `handler/editor.cljs`), and the reference component reads the block from the database reactively (`block-reference` in `components/block.cljs`), so the text shows at once.

Options weighed:

- **Prepare the garden again with the buffers' text on each id change.** Always correct, but a preparation of codekiln's garden takes far longer than a render of one page, and the person would watch the page wait after every `((`.
- **Render the page alone and overlay other buffers' blocks** (chosen). A new id that no prepared page knows can only matter to pages that refer to it, and the only such pages are open buffers, which the live view renders itself. Rendering stays one page long.
- **Write the id to the file on disk at once.** The `((` work already does this for a page with no open buffer. For an open buffer it would make the file and the buffer differ under the person's hands.

## Goals / Non-Goals

**Goals:**

- A new or removed `id::` on the edited page renders at once.
- A reference or embed shows a block whose id, or whose text, only another open buffer holds.

**Non-Goals:**

- Show other buffers' changes in a page's Linked References before a save. Those lists come from the prepared index, and redrawing them from every buffer is a larger change of its own.
- Draw a page that has no open buffer with other buffers' blocks. A page the browser shows from its file keeps the prepared drawing until a save; in the `((` flow the referring page is always the buffer being edited.

## Decisions

### Which id changes still answer `BlockIds`

An added id answers `BlockIds` when any other file of the garden writes it: a block that holds it keeps it on the file Logseq reads first, so the result depends on file order, and a page that refers to it would draw differently, as would this page's Linked References that copy it. Ids are random, so a mention anywhere counts. The render finds each file's ids once, the first time an edit changes the page's ids, and keeps the map for every later keystroke. New text that gives one id to two blocks also answers `BlockIds`, because Logseq keeps the id on the first block and `lsg`'s targets would name neither.

A removed id renders: a page that shows the block through a reference or embed and that this page's references list already answers `Transcluded`, because the block's contents, which include its id, changed. The existing check that the prepared page lost an id an earlier file holds stays.

### How the render reads other buffers

`render_text_with(source, text, unsaved)` copies the reference targets once per render, replaces each unsaved page's blocks with its new ones (`ReferenceTargets::replace_page`), and gives the embeds the unsaved page's parsed document. The edited page itself goes through the same replacement, which takes over from `move_page`. Parsing other buffers costs time, so the render skips the overlay when the edited text has no `((` and no `{{embed`, and skips an unsaved page whose text has neither `id::` nor `custom-id`/`custom_id`.

An id that two blocks hold names no block, as it does in a prepared garden; the overlay doesn't try to reproduce the loader's choice of the earlier file.

### When the live view redraws another page

When buffer B changes, the view compares, for each id B gives before and after the change, the block's lines with its children, and redraws each shown buffer page that names an id whose block changed. It also redraws each shown buffer page that holds an embed, which may show a whole page of B. A redraw that draws the same `<main>`, metadata and stylesheet sends nothing. The comparison scans B's lines without a full parse.

## Risks / Trade-offs

- [An unsaved page's other changes, such as a new link, don't reach the rendered page's embeds the way a fresh preparation would draw them] → the byte-for-byte promise holds when the unsaved pages change only ids and referenced block text; the spec says so, and the live view's other pages already show the prepared garden until a save.
- [Parsing other buffers on each keystroke slows the render] → the overlay runs only when the page refers to blocks or embeds, and skips a buffer whose text matches its file or holds no ids.
