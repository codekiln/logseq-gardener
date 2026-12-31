## Decision

Add `host.text(block)` to the live web view's plugin host. It returns a promise that settles with `{ found: true, content, block }` or `{ found: false, reason }`. `content` is the block's own text from the Neovim buffer, unsaved changes included, in exactly the form `host.edit` takes; `block` names the block at the version read, without its `uuid`, so `host.edit({ block, content })` can follow at once and settles as `stale` when the page changed in between. The host reads the text from `GET /_lsg/live/block`, which the view's own block editor already uses, so the language server doesn't change. A published site's host has no `text`, as it has no `edit`.

## Context

[PR #2135 · site plugins follow live page changes](https://github.com/codekiln/logseq-gardener/pull/2135) gave live-view plugins `host.block`, `host.onPageChanged` and `host.edit`. A plugin could replace a block's text but not read it, so its How To could only show a plugin that writes text it fully owns. [Issue #2139 · Let a live view plugin read a block's own text](https://github.com/codekiln/logseq-gardener/issues/2139) asks for the read.

The rendered page is no substitute for the source. Links lose their brackets, block references show the referenced text, property lines become a table and a block's children sit inside its `<li>`.

Logseq 0.10.15 answers this with [`logseq.Editor.getBlock`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api/block.cljs#L11-L28), exported from [`api.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L702). It returns the block's `BlockEntity`, or `null` when no block has that UUID, and the entity's `content` is the block's source text, the same text [`updateBlock`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L676-L684) replaces. Its `includeChildren` option adds the block's children.

The live view's server already returns a block's own text at `GET /_lsg/live/block?source&line&version`. It reads the text the editor sent with its latest change, through the same function that finds the lines `host.edit` replaces, and answers `409` with `stale` when the version is no longer the page's or the line holds no block, and with `closed` when no editor has the page open.

The names and result shapes weighed:

| Option | For | Against |
| --- | --- | --- |
| `host.text(block)` resolving `{ found, content, block }` | Short, like `block` and `edit`; returns a name for the version read, so the edit settles `stale` if the page changed after the read | A different name from Logseq's |
| `host.getBlock(block)` resolving an entity | Logseq's name | Promises an entity, with children, page and properties, that the host has no source for in the browser |
| `host.text(block)` resolving a string or `null` | Smallest | The plugin can't tell a stale name from a missing block, and must find the current name itself before it edits |

## Goals / Non-Goals

**Goals:**

- A plugin can read a block's text, change part of it and write it back with `host.edit`, and nothing else in the block changes.
- The text a plugin reads is what the person sees in Neovim, saved or not.

**Non-Goals:**

- Read a block's children and properties as data, as Logseq's `getBlock` with `includeChildren` and its `properties` field do. A plugin that needs them can read each child by its own name.

## Decisions

### Return the text `host.edit` replaces

`content` is the block's text without its bullet or indentation, with its continuation lines and property lines, and without its children. The server finds those lines with the same function the edit uses, so reading then writing back unchanged text is a no-op, and changing one word changes only that word. This matches Logseq, whose `getBlock` returns in `content` the text that `updateBlock` replaces. Following [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md), the result field keeps Logseq's name, `content`, which is also the name `host.edit` takes.

### Read from the editor's buffer through the existing endpoint

The server answers from the text Neovim sent with its latest change, not from the file, so an unsaved change is in the result. Reusing `GET /_lsg/live/block` keeps one path for the view's own editor and for plugins, as [My/Principle/Simplify/Minimize Surface Area](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Minimize%20Surface%20Area.md) asks.

### Return a name that holds only for the version read

A name without a `uuid` holds only for its version, while `host.edit` follows a name with a `uuid` to the block's current line at the page's current version. If `text` returned the `uuid`, an edit after the person typed in the block would replace their typing. So the result's name is `{ uuid: null, line, version }`, with the line resolved from any `uuid` and the version the text came from: `host.edit` with it settles as `stale` after any change to the page, and the plugin reads again. A change to another block also makes the edit stale, which costs one more read. A stale read settles before any request, as `host.edit` does for the same name.

### Reasons a read finds nothing

`stale` covers every case where a fresh name might succeed: the version moved on, the line holds no block, a `uuid` names no block on the page, or no editor has the page open. `refused` means the server refused the request or did not answer. `host.edit` already reports a closed page as `stale`, so a plugin handles both members the same way.

## Risks / Trade-offs

- [The person types between the read and the edit] → The name `text` returns has no `uuid`, so `host.edit` sees its version is older than the page's, sends nothing and settles with `stale`, and the plugin reads again.
- [A plugin reads every block of a long page] → Each read is one request to the local server. The view's own editor reads the same way, one block at a time, and no limit is added.
