## Context

Logseq 0.10.15's `((` menu calls `search/block-search`, which searches an index that `block->index` builds from each block's `:block/content` ([`search/db.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search/db.cljs#L23-L35)). The content is every line of the block, without its children. In the desktop app `strict-block->index` first removes the hidden properties with [`remove-built-in-properties`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L361-L377), which takes out each key of `hidden-properties`: the [hidden built-in keys](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/property.cljs#L68-L79), the card scheduling keys the flashcards register there, and the graph's `:block-hidden-properties`. The menu draws each result as the block's whole content with its parent blocks above it ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L178-L205)).

lsg kept one normalized first line per bullet at index time and matched block ids against a first line computed on each request.

## Goals / Non-Goals

**Goals:**

- `((` finds a block by words on any of its lines, leaving out the properties Logseq hides, as Logseq does.
- A person can read the whole of the block they are about to pick.
- Typing after `((` stays as fast on a large garden as it is now.

**Non-Goals:**

- Leaving the block being typed and its parent blocks out of the menu, which Logseq does. [Issue #1643](https://github.com/codekiln/logseq-gardener/issues/1643) tracks it.
- Fixing the reference that `<C-n>` can leave in the line, which [Issue #1277 · A (( menu can leave ((id)) with an id no block holds after <C-n> presses](https://github.com/codekiln/logseq-gardener/issues/1277) tracks.

## Decisions

### Index each block's whole text once

Each `Bullet` keeps where the block's own text ends, the start of the next bullet, and its searched text: its lines without indentation, dash and hidden property lines, joined and normalized. The text ends at the next bullet or at a heading line at the top level, which Logseq reads as a block of its own. A block with an id looks up its bullet instead of building its first line on each keystroke. Matching and scoring now read the whole block, so a common word costs a little more: on logseq-encode-garden, `((the` took 77 ms where v0.0.195 took 74 ms, and `((how to` stayed within the typing budget. Building the whole text on each request instead would read every block's lines on each keystroke.

### Show the whole block as the item's documentation

A completion label is one line, and blink.cmp draws about sixty columns of it. LazyVim turns on blink.cmp's documentation window with `auto_show`, and the [Turn a Logseq feature into idiomatic LazyVim](../../../.claude/rules/logseq-to-lazyvim.md) rule maps Logseq's menus to the menus LazyVim users already have. The server sends the block's lines as Markdown `documentation` on each block item, so the window beside the menu shows the selected block, as Logseq's menu shows each block whole. The label stays the first line, which is the line a person recognizes the block by. This also answers [Issue #1281 · Two blocks that differ only past about sixty columns draw as the same line in the (( menu](https://github.com/codekiln/logseq-gardener/issues/1281): two blocks whose labels draw alike show different text in the window.

### Keep the `:LOGBOOK:` drawer and planning lines in the searched text

Logseq's content holds them, and `remove-built-in-properties` leaves them, so lsg searches them too.

## Risks / Trade-offs

- [A block matched by a word on a later line shows a label without that word] → The documentation window shows the word as soon as the item is selected.
- [Logseq skips a block longer than `:block/content-max-length`, 10000 characters by default] → lsg still offers such a block. Rare, and offering more is the safer side.
- [A paragraph at the top level after a bullet, with no dash, counts as the bullet's text] → Logseq writes a dash before each block, so such text is rare.
- [Logseq's `remove-property` takes out the first line of each hidden key and leaves a block that is one code fence as it is; lsg leaves out every hidden property line the parser reads] → The texts differ only for a block that repeats a hidden key or writes one inside a fence.
