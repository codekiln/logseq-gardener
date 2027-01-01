**Decision:** The live plugin host gains `getBlockProperty(block, key)`, `upsertBlockProperty(block, key, value)` and `removeBlockProperty(block, key)`, with Logseq's names and arguments. All three live in the browser's live host module, `host.mjs`: each reads the block with `text`, changes the property line in the text, and writes it back with `edit` under the name `text` returned. `lsg lsp` gets no new request. A new property goes after the block's other properties and before `collapsed::`, where Logseq 0.10.15 writes it.

## Context

The live plugin host gives a plugin `block`, `text`, `edit`, `insert`, `remove` and `registerSlashCommand` ([`archive/2026-12-30-live-plugin-host-api/design.md`](../archive/2026-12-30-live-plugin-host-api/design.md), [`archive/2026-12-31-live-plugin-insert-remove-blocks/design.md`](../archive/2026-12-31-live-plugin-insert-remove-blocks/design.md)). `text` returns a block's own text, property lines included, with a name that holds only for the version read; `edit` with that name settles `stale` when anyone changed the page in between. So a read-change-write built on the two is already safe against typing that came first.

Logseq 0.10.15, read at the `0.10.15` tag:

- `upsert_block_property`, `remove_block_property` and `get_block_property` ([`api.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L742-L753)) call `set-block-property!` and `remove-block-property!` ([`editor/property.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor/property.cljs#L73-L140)), and read `:block/properties`.
- `batch-set-block-property!` strips the block's property lines, then writes them back in `:block/properties-order`, with a new key appended at the end. Removing a key writes the rest back without it. The order keeps `id` where it was, so a new property goes after `id::`.
- The parser takes `collapsed` out of the properties and their order ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L587-L591)), and the file writer adds `collapsed:: true` back as the last property ([`file/core.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/file/core.cljs#L20-L30)). So in the file, `collapsed::` stays last.
- `insert-property` lower-cases the key, trims the value, and with no properties puts the line right after the block's first line ([`property.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L226-L318)). A property line is one that `simplified-property?` matches: `^\s?[^ ]+::`.
- `getBlockProperty` returns the parsed value, such as a set of page names for `tags::`; the file keeps the text.

## Goals / Non-Goals

**Goals:**

- A plugin reads, sets and removes one property of a block without handling the block's text.
- The property lands on the line Logseq would write it on, so the file reads the same as one Logseq edited.
- A change settles as `edit` does, so a plugin author learns one pattern.

**Non-Goals:**

- `getBlockProperties`, which returns every property. A plugin can read the text; it can come in its own issue.
- Parsed values. `getBlockProperty` returns the text the buffer holds, since `lsg` has no parsed block in the browser; a plugin splits `a, b` itself.
- Rewriting the block's other property lines as Logseq does when it writes them all back, such as turning `key::value` into `key:: value`. Only the named property's line changes.
- Org-mode `:PROPERTIES:` drawers. `lsg` reads Markdown gardens.

## Decisions

### Logseq's names and arguments

The issue names Logseq's calls, and a plugin that ports `logseq.Editor.upsertBlockProperty(uuid, 'status', 'done')` should read the same with `host.` in front. So these three take positional arguments, unlike `edit`'s single object, and `block` may be a `uuid` string as well as a name. The earlier calls took short names because the host had no Logseq counterpart beside them; here Logseq's three names are the clearest. The host API stays at version `1`; a plugin checks `if (host.upsertBlockProperty)` as it checks `edit`.

Alternative considered: `host.property({ block, key, value })` in the style of `edit`. Rejected: it reads as a new API to learn, and every ported plugin would need rewriting.

### In the browser, on top of `text` and `edit`

The three calls compute the new text in `host.mjs` and send it with the existing edit request. This keeps the change out of `blocks.rs`, `mod.rs` and `http.rs`, where other workers are changing code at the same time, and it inherits `edit`'s stale check, confirmation and time limit. The cost is a read before every write, one extra local request, which a plugin's occasional property change can afford.

Alternative considered: a `property` action on `/_lsg/live/edit`, computed in Rust. Rejected for now: it would skip the read, but it duplicates `edit`'s confirmation for no change a person would notice.

### Where the line goes

A property that exists keeps its line and takes the new value. A new property goes after the last property line, before `collapsed::` when that is last, or on the line after the block's first line when the block has none. When the first line is no title, such as a code fence, the properties start on the first line. The key matches any letter case, with `_` read as `-`, and is written in lower case, as Logseq's parser and writer treat it. Logseq's `getBlockProperty` matches the key only as passed; matching any case here costs a ported plugin nothing. `id::` is not kept last, because Logseq doesn't keep it last.

### Results

`getBlockProperty` settles with the value or `null`, as Logseq's returns the value or nothing; a plugin that needs to know why calls `text`. The two changes settle with `edit`'s result, `{ landed: true, block }` or `{ landed: false, reason }`; Logseq's return nothing, so the extra result costs a ported plugin nothing. Removing a property the block lacks, or setting one to the value it has, sends no edit and settles `landed` with the name `text` returned, since the buffer already holds the wanted text. A value with a line break would split the property across lines, so it settles `refused` without a request.

### Logseq parity rule

These calls change lines inside one block and decide no page that `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply. A reference in a property value makes a page as any typed reference does.

## Risks / Trade-offs

- [A property value set by a plugin differs from what Logseq would write for a collection, such as an array.] → The value is converted with `String`, as Logseq converts a JavaScript value it receives; the reference says so.
- [A block whose first line opens a code fence, or whose body holds `key:: value` further down.] → Logseq's `insert-property` decides from the parsed block whether the first line is a title; the browser has no parser, so `host.mjs` treats a first line that opens a code fence, a quote or a table as no title and writes the property first. Body lines after the first non-property line stay untouched.

## Migration Plan

No migration. Existing plugins see three new members and nothing else changes.
