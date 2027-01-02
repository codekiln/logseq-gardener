## Decision

The live view draws an empty page for any name no page has, the way it drew an empty journal, and remembers the file a link to the name opens. `lsg lsp` answers a plugin's `host.openPage` and `host.createPage` with that page's address, so the browser goes there. While a Neovim buffer holds the file, the page's one empty block is the buffer's first line, so typing in it writes the buffer; saving the buffer gives the page its file at the same address.

## Context

Logseq 0.10.15's page view ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L405-L460)) finds the page by its name in lower case, and for a name no page has adds the page to its database, with no file, and shows a dummy block with "Click here to edit..." ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L113-L148)). Typing in the block writes the page's file. `createPage` with no properties makes the same page and goes to it ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L555-L570)).

The live view already drew an empty journal for the journal keys: `PreviewSite::render_empty_journal` draws a page with no file at the route publishing gives the title, and the site thread keeps it until a preparation gives that route a page. [Issue #2545](https://github.com/codekiln/logseq-gardener/issues/2545) left a name no page has out, and `createPage` answered no route for a page with no file.

The live view edits a page through the Neovim buffer that holds its file: the browser names the file and the buffer's version, and `lsg lsp` sends the edit to Neovim. A page is drawn from its buffer only when the prepared garden has a page for the file.

## Goals / Non-Goals

**Goals:**

- A plugin goes to a page that doesn't exist yet, and the person can start writing in it.
- The empty page takes the address the saved page will have, so links, history and Neovim's following agree before and after the save.

**Non-Goals:**

- Drawing the buffer's text on the empty page before the save. Drawing a page from text needs a page the prepared garden knows, and a file that doesn't exist isn't one yet. The page keeps its drawing and says the text shows after the save.
- Writing the file from the browser. Every edit in the live view goes through Neovim's buffer, which the person saves, so the empty page works the same way.
- Typing in the empty page while following is off. No buffer holds the file then, so the block takes no edit.

## Decisions

- **One empty page for every name.** `render_empty_journal` becomes `render_empty_page`, which draws any title and a journal page for a title in the garden's journal format. The empty journal gets the same empty block, which matches Logseq, where an empty journal shows the dummy block too. Alternative: a second function for pages. That repeats the route and the drawing.
- **The file is the one a link opens.** `lsg lsp` takes the path from `new_page_path`, as `gd` on a link to the name does, and titles the page as given. When a file is already at that path but the name finds no page, such as `pages/Secret.md` when `:hidden` lists it, the name finds nothing, so an empty page never stands in for a file that exists. A page Logseq creates in every graph, such as `TODO`, is no page the live view draws until something names it, so it gets an empty page titled as Logseq spells it.
- **The site thread keeps each empty page's file.** The thread keeps the title and the file of each empty page by route. A buffer for that file, a cursor in it and Neovim's following reach the empty page through it, as they reach a page with a file through the prepared garden.
- **An empty buffer draws the editable block; text waits for the save.** While the buffer is empty, the block carries line 1 and the buffer's version, so the browser's editor sends its edit to Neovim as on any page. Once the buffer holds text, the page can't be drawn from it, so the view keeps the last drawing and says the text shows after the save, as it does for a change that needs a new preparation.

## Risks / Trade-offs

- [The typed text doesn't show on the page until the save] → The page says so. Logseq shows it at once because it writes the file as the person types; the live view leaves saving to Neovim, as on every page.
- [A title the file name can't hold, such as `Node.js` in a `:legacy` garden, gives the saved page another address] → The view drops the empty page once its file has a page, so the buffer's cursor and Neovim's following lead to the saved page's address from then on.
- [Only one edit lands before the save] → The page says the text shows after the save. [Issue #2593](https://github.com/codekiln/logseq-gardener/issues/2593) tracks drawing the buffer's text before the save.
