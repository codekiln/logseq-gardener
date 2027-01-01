**Decision:** The browser alone handles both keys. It finds the link nearest the caret in the editor's text with Logseq 0.10.15's patterns and order, saves the block through the edit request, and then acts on the link's element in the redrawn block: `Mod+O` clicks it, so the click that already opens a page in Neovim runs, and `Mod+Shift+O` Shift-clicks it, so the site's sidebar opens it. A web address needs no element and opens in a new tab. Neither key joins the command palette, because Logseq's palette leaves them out.

## Context

A click on a link to another page of the view posts the link's route to `/_lsg/live/visit` and lets the browser load the page, and `lsg lsp` opens the page in Neovim while following is on ([Issue #2188](https://github.com/codekiln/logseq-gardener/issues/2188)). A Shift-click on a page link, a tag, a block reference or a bullet opens it in the site's right sidebar, which `shell.js` loads on wide windows; the block menu's Open in sidebar already works by Shift-clicking a bullet. The block editor hides the block's drawn nodes while it is open, and `send('text', …, after)` saves the text and hands `after` the block's redrawn element.

Logseq 0.10.15 binds `mod+o` to `:editor/follow-link`, which runs `follow-link-under-cursor!`, and `mod+shift+o` to `:editor/open-link-in-sidebar`, which runs `open-link-in-sidebar!` ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L214-L219)). Both sit in the `block-editing-only` group. In [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1102-L1186):

- `extract-nearest-link-from-text` collects every match of `\[\[([^\]]+)]]`, the block reference pattern `\(\(<uuid>\)\)` and `#\S+` in the block's text, and for `follow-link` also `[^\s\(\[]+://[^\s\)\]]+`. It scores a match 0 when the caret is inside it or at either end, and otherwise by minus its distance from the caret, and takes the highest score; on a tie, the earlier kind in that list wins, then the earlier match.
- `follow-link-under-cursor!` opens a web address with `window.open` and keeps editing. For a page it leaves the editor and goes to the page. A block reference's uuid goes the same way, to `insert-first-page-block-if-not-exists!`, which opens or creates a page named after the uuid.
- `open-link-in-sidebar!` ignores web addresses, adds the page or block to the right sidebar when it exists, and keeps editing.

## Goals / Non-Goals

**Goals:**

- A person follows a link from the block editor with Logseq's keys, and Neovim follows along as for a click.
- The block's typed text is saved before the link opens, so the person loses nothing.

**Non-Goals:**

- Creating a page the link names when the site has no route for it. Logseq creates the page; every page a link names already has a route in `lsg`'s site, except one the garden hides, which stays hidden.
- The keys outside the block editor. Logseq binds them only while editing.
- The keys in the command palette, as the next section explains.

## Decisions

### Leave the keys out of the palette, as Logseq does

The issue says both keys appear in the `Mod+Shift+P` palette. Logseq 0.10.15's palette lists the shortcuts of `editor-global`, `global-prevent-default` and `global-non-editing-only` only ([`command_palette.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/command_palette.cljs#L23-L27)), and both keys are in `block-editing-only`, as bold is. The live view's palette requirement lists only the commands Logseq's palette lists, so the view follows the code, as [Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md) asks and as [Issue #2329](https://github.com/codekiln/logseq-gardener/issues/2329) did where its summary and Logseq's code differed.

### Find the link in the browser, with Logseq's patterns

The browser reads the editor's text and caret and applies Logseq's patterns and scoring, with these differences, each where Logseq's bare `#\S+` matches text its own parser never links:

- A tag counts only at the start of the text or after a space, not in a web address's fragment.
- A tag's name starts with neither `#` nor `+`, so a heading's `##` and `#+BEGIN_QUOTE` are no tags.
- A tag's name ends before trailing punctuation, so `#Pear,` names `Pear`.
- `#[[multi word]]` is one tag named `multi word`, not a page named `[[multi`.

### Go to a referenced block

Logseq's `Mod+O` on a block reference opens or creates a page named after the uuid. The live view goes to the block, as a click on the reference does, since a page named after a uuid helps no one.

### Open the link through its drawn element

After the save, the redrawn block holds an element for each link its text makes, with the route the site gives it. The browser finds the element for the chosen link and clicks or Shift-clicks it, so each key does exactly what the mouse does, including Back in the browser and Neovim following along. A block reference's element is the `a.block-ref-link` whose address ends in `#block-<uuid>`. A page link's or tag's element is the one at the same position among the block's page links and tags, when the block draws as many as its text holds; a page embed's header counts for its `[[Page]]`. Position comes first, so `[Pear]([[Apple]]) see [[Pear]]` opens `Pear` for the second link. When the counts differ, such as with `[[x]]` in inline code, the browser takes the link whose text, without a leading `#`, matches the name in any letter case.

A new request that turns a name into a route was considered and rejected: the site's renderer already resolves names, aliases and namespaces into each link's address, and a second resolver in `lsg lsp` could disagree with it.

### Save first, as Logseq does

Logseq's `follow-link` leaves the editor, which saves the block. The browser saves with the edit request before it looks for the element, so a link typed a moment ago has its element. When the text is unchanged, nothing is sent. When the link has no element, such as a page the garden hides, the editor opens again at the caret and the view says there is no page to open. `Mod+Shift+O` always opens the editor again at the caret, as Logseq keeps editing. A web address opens without a save, as in Logseq.

### Do nothing when the window has no right sidebar

The site draws its right sidebar only on a wide window. Without it, `Mod+Shift+O` does nothing, as the block menu leaves out Open in sidebar.

### Logseq parity rule

The keys open pages through the routes the site already gives each link, and decide no page `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) follow the requirement `Serve a garden's pages as publishing renders them` and `Open the clicked page in Neovim`.

## Risks / Trade-offs

- [A link whose label differs from its page name, in a block with more page links than drawn links, such as one inside inline code, finds no element.] → The view says there is no page to open, and a click on the link still works.
- [Chromium reserves some keys.] → `Ctrl+O`, `Cmd+O` and `Cmd+Shift+O` reach the page, which prevents the browser's own action.

## Migration Plan

No migration.
