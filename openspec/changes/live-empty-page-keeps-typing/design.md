## Decision

The live view draws an empty page's buffer text with a new `PreviewSite::render_unsaved_page`. The call runs the render the live view already uses for an edited page, with the new file standing in as a page whose file held nothing before. So the page shows the text as the saved file will show it, and each browser edit lands as on any page.

## Context

Logseq 0.10.15 adds a page with no file to its database when a person opens it, and shows a dummy block with "Click here to edit..." ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L113-L148)). Typing in the block makes a real block of the page and writes the file, and the editor stays open, so the person keeps typing and Enter starts the next block.

[PR #2590](https://github.com/codekiln/logseq-gardener/pull/2590) gave the live view an empty page for a name no page has. While Neovim's buffer of the page's file is empty, the page's block carries the buffer's first line and takes an edit. After that edit the buffer holds text, and `PreviewSite::render_text_with` draws a page from text only for a file the prepared garden has. So the page kept its empty drawing and said the text shows after the save.

The options were:

- **Wait for the save**, as before. This is the simplest, but it breaks Logseq's flow on the page where a person writes the most blocks in a row.
- **Prepare the garden again after each keystroke** with the buffer's text as a file. This is correct, but a preparation takes far longer than a keystroke in any garden of real size.
- **Render the new file's page from its text**, as `render_text_with` renders a prepared page and `render_new_page` renders a page that new text names ([Issue #2452](https://github.com/codekiln/logseq-gardener/issues/2452)). This reuses the checks that tell when a render would differ from a preparation, and it is as fast as any live render. This change takes it.

## Goals / Non-Goals

**Goals:**

- A person types in a new page in the live view and keeps typing before the first save, as in Logseq.
- The page drawn before the save matches what the saved file's page shows, so nothing jumps at the save.

**Non-Goals:**

- Drawing the default queries on a new page of today's journal before its save. The garden's index has no blocks for the page yet, so a query on the page waits for the save.

## Decisions

- **The new file stands in as a page that held nothing.** `render_edited`, the closure behind `render_text_with`, takes the title and route of an unsaved page as well as a prepared page's. For an unsaved page it compares the text with an empty document of the same path. Every check that decides whether a render matches a preparation then runs unchanged: page properties, block ids, new page names, embeds and the rest. Alternative: a render of its own for an unsaved page. That repeats the checks and drifts from them.
- **The route is the empty page's.** The caller passes the route `render_empty_page` answered, the route publishing gives the title, so the page keeps its address through the save. The call refuses a route another page holds, and a file the prepared garden has.
- **A few cases wait for the save.** A link to the page itself waits, because the prepared index has no page for the title and would draw the link as a link to a new page. A query waits, because the garden's index has no blocks for the page. Page properties wait, as they do on any page. The view then says the text shows after the save, with the reason, as it does on any page.
- **The journal kind comes from the title.** A title in the garden's journal format draws a journal, as `render_empty_page` draws one, and the file a link to that title opens is in the journals folder.

## Risks / Trade-offs

- [A plugin in the live view sees no page metadata for the page until the save] → The empty page had none either. The metadata comes from the prepared page, which exists after the save.
- [A new page's text that writes an existing page's title in another spelling waits for the save] → The render can't tell whether the new file respells that title, since Logseq's load order decides it, so it waits, as a prepared page does.
