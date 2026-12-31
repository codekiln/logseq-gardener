## Context

The [lsg/Ref/Plugin-Host-API](https://codekiln.github.io/logseq-gardener/lsg/Ref/Plugin-Host-API/) gives a site plugin a `host` object with `onPageAdopted(listener)`, called when the reader opens a page, and `persistentRegion(localId)`, an element kept across pages. The host owns navigation: it fetches the next page, and when the page's `revision` differs from the current one it keeps the current page and offers a link to the new build. The host is written for a site that changes only when it is published again.

The live web view prototype of [Issue #1313 · Explore a live web view that stays in sync with LazyVim](https://github.com/codekiln/logseq-gardener/issues/1313), written up on [lsg/Live-Web-View-Prototype](https://codekiln.github.io/logseq-gardener/lsg/Live-Web-View-Prototype/), served a page from the process that runs `lsg lsp` and redrew it after each change Neovim sent. It found what a plugin would miss in that view:

- `onPageAdopted` fires only on navigation, so a plugin never hears that the page it is on changed.
- A new `revision` on every keystroke would make the host offer a reload on every keystroke.
- The prototype named each block by its first line's number, which the browser's edit request then named. A plugin and the host need a name for a block that both understand.
- Neovim answers `applied: true` to an edit that names an older version of the buffer, and then drops the edit. Only Neovim's next change shows whether an edit landed.
- An edit from the browser reached the Neovim buffer in about 3 ms on a journal page and on the garden's largest page.

Logseq 0.10.15 answers the same needs in [`@logseq/libs`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts):

- `logseq.DB.onChanged` calls a listener with the changed `blocks` after each change to the graph, and `logseq.DB.onBlockChanged(uuid, callback)` with one block. Each hook returns a function that removes the listener.
- A block is a `BlockEntity` named by its `uuid`. Logseq gives every block a UUID in its database, but writes `id::` to the file only when something refers to the block.
- `logseq.Editor.updateBlock(srcBlock, content)` replaces a block's content; `insertBlock` and `removeBlock` add and remove blocks.
- Logseq adds a hook to the same API with an `@added` version instead of changing the API's version.
- Logseq runs no plugins on its published site.

The live view, [Issue #1905 · Serve a live web view from lsg lsp that stays in sync with Neovim](https://github.com/codekiln/logseq-gardener/issues/1905), was built by [PR #1925 · serve a live web view of the page you are editing](https://github.com/codekiln/logseq-gardener/pull/1925). It numbers each page's versions across every editor that shares the server, marks each block of the page's own outline with `data-lsg-line`, sends the browser the deepest block that changed as a replace or a splice, and settles an edit from the browser on Neovim's next change. It loaded no plugins: a preview, which the view prepares the garden as, never added the plugin host to a page.

## Goals / Non-Goals

**Goals:**

- A plugin hears when blocks of the open page change in the live view, and can end work that belongs to a block's old content.
- A plugin and the host name a block the same way, and the host can tell whether a name is still current.
- A plugin can ask the editor to change a block, and learns whether the change landed.
- A plugin can tell whether edits can land, from the host object alone.
- Every plugin written for API version 1 works unchanged on the published site and stays correct in the live view.

**Non-Goals:**

- Insert and remove blocks from a plugin, as Logseq's `insertBlock` and `removeBlock` do. They follow once `edit` has shown how edits are confirmed.
- Load plugins from `lsg publish --plugin` manifests in the live view. The live view first loads the first-party plugins that `:lsg/plugins` turns on, which ship inside `lsg` and are reviewed with it.
- Listen for changes to other pages, as Logseq's `logseq.DB.onChanged` does for the whole graph.

## Decisions

### Build on the live view, and ship the published members with the live ones

Every addition serves a page that changes while it is open, and only the live view has such pages, so this change was built after [Issue #1905](https://github.com/codekiln/logseq-gardener/issues/1905). The parts that also run on the published site, `onPageChanged` and `block`, are worth adding there only so a plugin keeps one code path for both views, so they ship with the live ones. This follows [My/Principle/Simplify/Minimize Surface Area](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Minimize%20Surface%20Area.md).

### Load the host and the turned-on plugins in the live view

The live view's pages load the plugin host and the browser modules of the plugins that `:lsg/plugins` turns on, as a published site does. `SiteOptions::live_host` carries the URL of the live module; when it is set, a preview adds the page metadata and the host to each page, and the metadata names the module under `live`. The live view sets it; `lsg preview` and publishing leave it unset, so their pages do not change.

### Leave navigation to the browser in the live view

The live view's script subscribes to the changes of one page, so a page the host adopted in place would keep showing the old page's changes. In the live view the host does not take over links or history, and a link loads the next page normally. The pages carry the revision `live`, which nothing compares.

### Keep API version 1 and add members

The additions are new members of the `host` object, and nothing a version 1 plugin uses changes meaning. Raising `apiVersion` to `2` would make every manifest and module change a number to keep working, which helps nobody. Logseq grows its plugin API the same way, marking each new hook with the version that added it. A plugin that must also run on an older `lsg` checks for the member before it calls it.

Alternative considered: `apiVersion: 2` for the live view only. Rejected, because a plugin would then ship two exports for the same behavior.

### Tell the live view apart by what the host offers

`host.edit` exists only where an edit can land, in the live view. A plugin that edits checks `if (host.edit)`, and on a published site it shows no edit control. A separate flag, such as `host.live`, could disagree with whether `edit` exists, for example in a later read-only live view; with no flag, that state cannot occur. `onPageChanged` and `block` exist in both views, so a plugin keeps one code path for reading. This follows [My/Principle/Make Illegal States Unrepresentable](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20Illegal%20States%20Unrepresentable.md) and [My/Principle/Simplify/Create Uniform Interfaces](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Create%20Uniform%20Interfaces.md).

The live view never compares `revision` between keystrokes. Its pages carry one `revision` for the life of the `lsg lsp` process, and a change arrives as an event with a page `version`, so the host never offers a reload for a change.

### Hear changes with `onPageChanged`, one page at a time

`host.onPageChanged(listener)` calls the listener after the host has updated the open page's `<main>` and rerun `lsg`'s page initializers on it, each with a signal of its own that aborts before the next rerun, with `{ page, main, version, blocks }`. Each entry in `blocks` has the block's name, `change` (`added`, `changed` or `removed`), its new `element` (`null` when removed) and a `signal`. The block's signal aborts when the block changes again, is removed, or the reader leaves the page, so a timer or a document listener that belongs to the block's old content ends with it. `onPageChanged` returns a function that removes the listener, as `onPageAdopted` does.

The event is about the open page only, because the live view holds one page in the browser. Logseq's `DB.onChanged` covers the whole graph because Logseq's plugins run beside the whole database; a page-scoped event matches what a browser plugin can see. Per-block signals follow from Logseq's `onBlockChanged`, which also scopes work to one block.

Alternative considered: one signal per change event. Rejected, because a plugin that keeps work on an unchanged block would have to restart it after every keystroke elsewhere on the page.

### Keep version 1 plugins correct in the live view

A plugin written for version 1 sets up its work in `onPageAdopted` and expects a fresh `<main>` each time it is called; work it added to a block, such as a button, would be added twice if the host called it again on a `<main>` patched in place. So in the live view, while any active plugin has an `onPageAdopted` listener and no `onPageChanged` listener, the host replaces `<main>` with a new element on each change, as navigation does, and then calls again the `onPageAdopted` listeners of each such plugin, with a new signal for that plugin and the previous one aborted. Plugins that do listen for changes receive every block as `changed` in that case. When no such plugin is active, the host updates only the changed blocks. A plugin with no listeners at all, such as one that only keeps a persistent region, does not force the slower path.

The new `<main>` comes from a copy that the live view's script makes of `<main>` as the server drew it, before any page script or plugin changes it, and keeps up to date with every change. The script runs right after `</main>` so it can make that copy, and keeps it only on a page that loads plugins.

Each plugin gets its own `onPageAdopted` signal in the live view, so calling one plugin again aborts none of another's work. The signal of a plugin with an `onPageChanged` listener stays unaborted across changes until the reader leaves the page. Persistent regions stay, so a playing recording keeps playing.

With Neovim's default `debounce_text_changes` of 150 ms, a plugin is called again at most every 150 ms while a person types. If the live view lowers that setting, the host may need to limit the calls itself.

### Name a block by its `id::`, or by its first line in a page version

`host.block(element)` returns the name of the block that holds `element`, or `null` outside any block. A name is `{ uuid, line, version }`:

- `uuid` is the UUID of the block's `#block-<uuid>` anchor, which the publisher writes for a block whose `id::` belongs to the page, and `null` otherwise. It is Logseq's name for a block. An element inside an embedded block or a block reference belongs to the block that shows the embed or reference.
- `line` is the number of the block's first line in the page's source, counted from 1 as Neovim shows it, and `version` is the document version of the page's buffer that Neovim last sent, which `line` belongs to.

On the published site there is no source version, so `line` and `version` are `null`, and `block` returns `null` for a block without a `#block-<uuid>` anchor: a name that identifies no block is never returned.

The host resolves a name with a `uuid` to the block's current line, so a plugin can keep it across changes. A name without a `uuid` holds only for its `version`; after a change, the plugin reads the new name from the event or from `host.block`.

Alternatives considered:

- Write `id::` into every block a plugin touches. Rejected: Logseq writes `id::` only when something refers to a block, and the file would change in ways the person did not ask for ([My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)).
- A hash of the block's text. Rejected: two blocks with the same text collide, and an edit changes the hash.
- The block's path of sibling positions. Rejected: inserting a block above it changes the path just as it changes the line, and the path is harder to read.

The host turns a name into the range `workspace/applyEdit` needs: it subtracts 1 from `line`, finds the block's last line from its marks on the page, and sends `version` as the document version. The name counts from 1 because a person reading a plugin's diagnostics compares it with Neovim's line numbers ([My/Principle/Make it Obvious](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20it%20Obvious.md)).

### Ask for an edit with `host.edit`, and settle it on Neovim's next change

`host.edit({ block, content })` replaces the text of the named block with `content`, as Logseq's `updateBlock` does. `content` is the block's own text without its bullet or indentation, continuation lines and property lines included, children excluded, so a plugin that keeps a block's `id::` keeps its property line in `content`. It returns a promise:

- When the name has no `uuid` and its `version` is older than the page's, the promise settles at once with `{ landed: false, reason: 'stale' }`, and nothing is sent, because Neovim would drop the edit.
- Otherwise the host sends the edit to Neovim with `workspace/applyEdit`, naming the version. The host follows the edit's first line through the ranges of Neovim's next change to the page. When the block that starts there has the text `content`, the promise settles with `{ landed: true, block }`, where `block` is the block's new name. When the next change does not hold it, the promise settles with `{ landed: false, reason: 'stale' }`.
- When Neovim refuses the edit, the promise settles with `{ landed: false, reason: 'refused' }`. When no change arrives within 2 seconds, it settles with `{ landed: false, reason: 'timeout' }`.

Neovim's `applied: true` alone never settles the promise, because Neovim answers it for an edit it then drops. The edit stays unsaved in the buffer, as if the person had typed it; saving stays with the person, as with any other change in Neovim.

### Load the live parts only in the live view

The published host stays one module under its 4 KB gzip budget. The live view's code, the change events' delivery and `edit`, goes in a second module, which the live view serves at `/_lsg/live/host.mjs` and the host imports only when the page metadata names it. A published page never requests it, and the host stays within [Requirement: Plugin budgets](../../specs/published-plugin-host/spec.md).

The live view's own script applies each change from Neovim, as before. After a change it tells the live module which blocks it replaced, removed and added, and the module turns them into `onPageChanged` events. A replaced block and the blocks under it pair up in order as `changed`; the rest are `removed` or `added`. An edit goes through the endpoint the live view's own block editor uses, which already settles an edit on Neovim's next change; the answer for a landed edit now carries the page version as well as the line. An answer that the page is no longer open in Neovim settles as `stale`.

### Logseq parity rule

This change decides no page that `lsg` knows, offers, shows or publishes, so the page cases of `.claude/rules/logseq-parity.md` do not apply. It follows Logseq 0.10.15's plugin API where that API answers a question, as the decisions above cite.

## Risks / Trade-offs

- [A name without a `uuid` goes stale after any change above the block, so an edit sent while the person types above it fails as `stale`.] → The promise says so, and the plugin can read the block's new name and try again. A plugin that must hold a block across changes can ask the person to give the block an `id::`.
- [Calling a version 1 plugin's `onPageAdopted` after each change repeats its setup while the person types.] → With Neovim's default `debounce_text_changes`, changes come at most every 150 ms while a person types, and the plugin can register `onPageChanged` to do less. If the live view lowers that setting, the host limits the calls itself.
- [While any plugin lacks `onPageChanged`, every change replaces the whole `<main>`, which the prototype found slow on a very large page.] → First-party plugins move to `onPageChanged` as they are written for the live view, so the slow path lasts only while an older plugin is turned on.
- [When the person types in the same block before Neovim sends the change that carries an edit, the block no longer equals `content`, and an edit that landed settles as `stale`.] → The plugin reads the block again and decides whether to retry; the result never claims an edit landed when the text says otherwise.
- [The 2-second timeout is a guess: the prototype measured 3 ms from edit to buffer, but not a busy Neovim.] → Measured on 2026-12-30 with a debug build on logseq-encode-garden's largest page, 1,602 lines: an edit settled in 72 ms median and 103 ms at most over 20 edits, so 2 seconds stays.
- [The first-party plugins that ship today get a page's metadata only from their build step, and the live view cannot yet redraw such a page before it is saved: `render_text` answers `PrepareAgain::Plugins`.] → The API works for any plugin on any page the view can redraw, as the live view's browser test shows. [Issue #2138 · Redraw pages that first-party plugins contribute to in the live view](https://github.com/codekiln/logseq-gardener/issues/2138) lets the view redraw them.
- [The live view sends the deepest changed block whole, so a change to a block's own text reports the blocks under it as `changed` too, and ends their signals.] → A plugin sets their work up again from the event; the blocks around the changed one keep their signals.

## Migration Plan

No migration. Existing plugins and published sites keep working; the new members appear in the host when they are built.
