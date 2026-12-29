## Context

The [lsg/Ref/Plugin-Host-API](https://codekiln.github.io/logseq-gardener/lsg/Ref/Plugin-Host-API/) gives a site plugin a `host` object with `onPageAdopted(listener)`, called when the reader opens a page, and `persistentRegion(localId)`, an element kept across pages. The host owns navigation: it fetches the next page, and when the page's `revision` differs from the current one it keeps the current page and offers a link to the new build. The host is written for a site that changes only when it is published again.

The live web view prototype of [Issue #1313 · Explore a live web view that stays in sync with LazyVim](https://github.com/codekiln/logseq-gardener/issues/1313), written up on [lsg/Live-Web-View-Prototype](https://codekiln.github.io/logseq-gardener/lsg/Live-Web-View-Prototype/), served a page from the process that runs `lsg lsp` and redrew it after each change Neovim sent. It found what a plugin would miss in that view:

- `onPageAdopted` fires only on navigation, so a plugin never hears that the page it is on changed.
- A new `revision` on every keystroke would make the host offer a reload on every keystroke.
- The prototype named each block by its first line's number, which the browser's edit request then named. A plugin and the host need a name for a block that both understand.
- Neovim answers `applied: true` to an edit that names an older version of the buffer, and then drops the edit. Only Neovim's next change shows whether an edit landed.
- An edit from the browser reached the Neovim buffer in about 3 ms on a journal page and on a 1,602-line page.

Logseq 0.10.15 answers the same needs in [`@logseq/libs`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts):

- `logseq.DB.onChanged` calls a listener with the changed `blocks` after each change to the graph, and `logseq.DB.onBlockChanged(uuid, callback)` with one block. Each hook returns a function that removes the listener.
- A block is a `BlockEntity` named by its `uuid`. Logseq gives every block a UUID in its database, but writes `id::` to the file only when something refers to the block.
- `logseq.Editor.updateBlock(srcBlock, content)` replaces a block's content; `insertBlock` and `removeBlock` add and remove blocks.
- Logseq adds a hook to the same API with an `@added` version instead of changing the API's version.
- Logseq runs no plugins on its published site.

The live view itself, [Issue #1905 · Serve a live web view from lsg lsp that stays in sync with Neovim](https://github.com/codekiln/logseq-gardener/issues/1905), is not built yet, and it depends on [Issue #1904 · Render one page from the index's current text without preparing the whole site](https://github.com/codekiln/logseq-gardener/issues/1904). Open [PR #1893 · turn on each first-party plugin's parts in every lsg layer](https://github.com/codekiln/logseq-gardener/pull/1893) is changing how first-party plugins are turned on in the language server and Neovim; this change touches none of its files.

## Goals / Non-Goals

**Goals:**

- A plugin hears when blocks of the open page change in the live view, and can end work that belongs to a block's old content.
- A plugin and the host name a block the same way, and the name tells the plugin whether it is still current.
- A plugin can ask the editor to change a block, and learns whether the change landed.
- A plugin can tell whether edits can land, from the host object alone.
- Every plugin written for API version 1 works unchanged on the published site and stays correct in the live view.

**Non-Goals:**

- Insert and remove blocks from a plugin, as Logseq's `insertBlock` and `removeBlock` do. They follow once `edit` has shown how edits are confirmed.
- Load plugins from `lsg publish --plugin` manifests in the live view. The live view first loads the first-party plugins that `:lsg/plugins` turns on, which ship inside `lsg` and are reviewed with it.
- Listen for changes to other pages, as Logseq's `logseq.DB.onChanged` does for the whole graph.

## Decisions

### Build nothing until the live view exists

Every addition serves a page that changes while it is open, and only the live view has such pages. The parts that would also run on the published site, `onPageChanged` and `block`, would have no caller there: no change ever arrives, and a block name without an edit to send it in helps no plugin today. Building them now would add bytes to every published page with plugins for no reader benefit. So the change is a plan, and its tasks start after [Issue #1905](https://github.com/codekiln/logseq-gardener/issues/1905) serves the live view. Issue #1906 stays open for the implementation. This follows [My/Principle/Simplify/Minimize Surface Area](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Minimize%20Surface%20Area.md).

### Keep API version 1 and add members

The additions are new members of the `host` object, and nothing a version 1 plugin uses changes meaning. Raising `apiVersion` to `2` would make every manifest and module change a number to keep working, which helps nobody. Logseq grows its plugin API the same way, marking each new hook with the version that added it. A plugin that must also run on an older `lsg` checks for the member before it calls it.

Alternative considered: `apiVersion: 2` for the live view only. Rejected, because a plugin would then ship two exports for the same behavior.

### Tell the live view apart by what the host offers

`host.edit` exists only where an edit can land, in the live view. A plugin that edits checks `if (host.edit)`, and on a published site it shows no edit control. A separate flag, such as `host.live`, could disagree with whether `edit` exists, for example in a later read-only live view; with no flag, that state cannot occur. `onPageChanged` and `block` exist in both views, so a plugin keeps one code path for reading. This follows [My/Principle/Make Illegal States Unrepresentable](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20Illegal%20States%20Unrepresentable.md) and [My/Principle/Simplify/Create Uniform Interfaces](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Create%20Uniform%20Interfaces.md).

The live view never compares `revision` between keystrokes. Its pages carry one `revision` for the life of the `lsg lsp` process, and a change arrives as an event with a page `version`, so the host never offers a reload for a change.

### Hear changes with `onPageChanged`, one page at a time

`host.onPageChanged(listener)` calls the listener after the host has updated the open page's `<main>` and rerun `lsg`'s page initializers on it, with `{ page, main, version, blocks }`. Each entry in `blocks` has the block's name, `change` (`added`, `changed` or `removed`), its new `element` (`null` when removed) and a `signal`. The block's signal aborts when the block changes again, is removed, or the reader leaves the page, so a timer or a document listener that belongs to the block's old content ends with it. The function returns a function that removes the listener, as `onPageAdopted` does.

The event is about the open page only, because the live view holds one page in the browser. Logseq's `DB.onChanged` covers the whole graph because Logseq's plugins run beside the whole database; a page-scoped event matches what a browser plugin can see. Per-block signals follow from Logseq's `onBlockChanged`, which also scopes work to one block.

Alternative considered: one signal per change event. Rejected, because a plugin that keeps work on an unchanged block would have to restart it after every keystroke elsewhere on the page.

### Keep version 1 plugins correct in the live view

A plugin written for version 1 sets up its work in `onPageAdopted` and expects the page to stay as it found it. In the live view, after each change, the host calls the `onPageAdopted` listeners again of every plugin that has registered no `onPageChanged` listener, with a new signal for that plugin and the previous one aborted. Persistent regions stay, so a playing recording keeps playing. A plugin that registers `onPageChanged` handles changes itself and is not called again.

Neovim sends at most one change every 150 ms while a person types quickly, so a plugin is called again at most that often.

### Name a block by its `id::`, or by its first line in a page version

`host.block(element)` returns the name of the block that holds `element`, or `null` outside any block. A name is `{ uuid, line, version }`:

- `uuid` is the block's `id::` when it has one, and `null` otherwise. It is Logseq's name for a block, and the published site already marks such a block with `#block-<uuid>`.
- `line` is the number of the block's first line in the page's source, counted from 1 as Neovim shows it, and `version` is the page version that line belongs to. On the published site there is no source version, so `line` and `version` are `null`.

The host resolves a name with a `uuid` to the block's current line, so a plugin can keep it across changes. A name without a `uuid` holds only for its `version`; after a change, the plugin reads the new name from the event or from `host.block`.

Alternatives considered:

- Write `id::` into every block a plugin touches. Rejected: Logseq writes `id::` only when something refers to a block, and the file would change in ways the person did not ask for ([My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)).
- A hash of the block's text. Rejected: two blocks with the same text collide, and an edit changes the hash.
- The block's path of sibling positions. Rejected: inserting a block above it changes the path just as it changes the line, and the path is harder to read.

A line and a version is what Neovim's own edits name: `workspace/applyEdit` names a document version and a line, so the host passes the name through without translating it. The line counts from 1 because a person reading a plugin's diagnostics compares it with the line numbers in Neovim ([My/Principle/Make it Obvious](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20it%20Obvious.md)).

### Ask for an edit with `host.edit`, and settle it on Neovim's next change

`host.edit({ block, content })` replaces the text of the named block, all of its own lines and none of its children's, with `content`, as Logseq's `updateBlock` does. It returns a promise:

- When the name has no `uuid` and its `version` is older than the page's, the promise settles at once with `{ landed: false, reason: 'stale' }`, and nothing is sent, because Neovim would drop the edit.
- Otherwise the host sends the edit to Neovim with `workspace/applyEdit`, naming the version. When Neovim's next change to the page holds the block with `content`, the promise settles with `{ landed: true, block }`, where `block` is the block's new name. When the next change does not hold it, the promise settles with `{ landed: false, reason: 'stale' }`.
- When Neovim refuses the edit, the promise settles with `{ landed: false, reason: 'refused' }`. When no change arrives within 2 seconds, it settles with `{ landed: false, reason: 'timeout' }`.

Neovim's `applied: true` alone never settles the promise, because Neovim answers it for an edit it then drops. The edit stays unsaved in the buffer, as if the person had typed it; saving stays with the person, as with any other change in Neovim.

### Load the live parts only in the live view

The published host stays one module under its 4 KB gzip budget. The live view's code, the change events' delivery and `edit`, goes in a second module that the host imports only when the page metadata says the page is live. A published page never requests it, as [Requirement: No plugin cost without plugins](../../specs/published-plugin-host/spec.md) asks of plugins today.

### Logseq parity rule

This change decides no page that `lsg` knows, offers, shows or publishes, so the page cases of `.claude/rules/logseq-parity.md` do not apply. It follows Logseq 0.10.15's plugin API where that API answers a question, as the decisions above cite.

## Risks / Trade-offs

- [A name without a `uuid` goes stale after any change above the block, so an edit sent while the person types above it fails as `stale`.] → The promise says so, and the plugin can read the block's new name and try again. A plugin that must hold a block across changes can ask the person to give the block an `id::`.
- [Calling a version 1 plugin's `onPageAdopted` after each change repeats its setup while the person types.] → Neovim limits changes to one every 150 ms while typing quickly, and the plugin can register `onPageChanged` to do less.
- [The 2-second timeout is a guess: the prototype measured 3 ms from edit to buffer, but not a busy Neovim.] → The implementation measures it in the live view's tests and adjusts the number in this spec if needed.
- [Issue #1905 may find that the live view sends changes differently than this plan assumes, such as whole pages before changed blocks.] → The events are defined by what a plugin sees, the changed blocks, not by what the server sends; the host can compute changed blocks from whole pages.

## Migration Plan

No migration. Existing plugins and published sites keep working; the new members appear in the host when they are built.
