## Decision

Add `host.getPage(name)` and `host.getPageBlocksTree(name)` to the live view's plugin host. Both ask one new route, `GET /_lsg/live/page`, which the language server answers from its garden index. A name finds a page as Logseq 0.10.15's `get-page` finds it: by the page's lower-case name, so an alias finds the alias's own page, which has no blocks and lists the page it stands for under `alias`.

## Context

Logseq 0.10.15's `get_page` and `get_page_blocks_tree` ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L542-L548), [api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L770-L776)) both call `db-model/get-page`, which looks up `[:block/name (page-name-sanity-lc name)]` ([model.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1040-L1044)), or a page uuid when the name parses as one. A name is found when Logseq's database has a page entity with that lower-case name. That covers every page the [Logical Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md) rule lists: a file, a link, a tag, a page-valued property, an alias, a namespace parent, a property key and the pages Logseq creates in every graph.

An alias is its own page entity. The graph parser writes `{:block/name "b", :block/original-name "B", :block/alias [source …]}` for each name in a page's `alias::` ([extract.cljc](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/extract.cljc#L65-L94)). `getPage("B")` returns that entity, and `getPageBlocksTree("B")` returns its blocks, which are none. The issue asked for names to resolve "by alias". Following Logseq here means a plugin written for Logseq gets the same answer in `lsg`, which is what [Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md) asks for; the plugin reads `alias` to reach the source page, as it would in Logseq. Logseq's `alias` holds database ids, `{ id }`; `lsg` gives pages no ids, so it holds `{ name }`, and the reference says how to port a plugin.

The results pass through `normalize-keyword-for-json` ([utils.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/sdk/utils.cljs#L6-L18)), which turns every key into camel case: `originalName`, `journalDay`, `preBlock?`, and property keys such as `dueDate` for `due-date::`.

`lsg lsp` already holds every page of the garden in its index, with each open buffer's unsaved text in place of the file's (`set_buffer`). The live view's server already asks the language server's main loop for a block's text (`ToMain::BlockText`) and for an export; a page lookup is one more request of the same kind.

## Goals / Non-Goals

**Goals:**

- A live view plugin reads any page of the garden and its blocks, with the same names and shape a Logseq plugin reads.
- A block of the page the live view shows comes with a name that `host.text` and `host.edit` accept.

**Non-Goals:**

- The same two calls on the published site, which would need the whole garden in the browser. A `{{renderer}}` view on a published page can fetch what it needs from the built site for now.
- `getPage` and `getPageBlocksTree` by a page's database id or uuid. `lsg` gives pages no ids, so both answer `null`.
- Editing a page that no Neovim has open, which the epic leaves for later.

## Decisions

### One route for both calls

`GET /_lsg/live/page?name=<name>&blocks=1&source=<open page>` answers `{ "page": … }` and, with `blocks=1`, `"blocks": […]`. The route sits behind the live view's token, as `/_lsg/live/block` does. One route keeps the lookup in one place; the flag spares `getPage` the cost of building a tree.

Alternative: two routes. Rejected, since both need the same lookup and only differ in what they return.

### Finding the page

The server reads the names of the index's documents, and then the index's list of pages with no file (`knows_page`), and decides:

- The name is a document's own title, letter case ignored: that document's page, with its file.
- The name is an alias of a document: the alias's page, with no file and no blocks, and `alias` listing the source page and the source's other aliases, as the graph parser writes them.
- Otherwise, when the index knows the name (`knows_page`: a link, a tag, a page-valued property, a namespace parent, a property key or a built-in page): a page with no file and no blocks.
- A name that spells a date in a form other than the garden's journal title format, such as `Dec 31st, 2026` where journals are titled `2026-12-31 Thu`: `null`. The index leads a link written that way to the journal, but Logseq's database has no page with that name.
- Today's journal, which Logseq creates when it starts: a page with no file when no file holds it.
- A name with a space at either end: `null`, since Logseq keeps the space and no page has such a name.
- Otherwise, and for a name that parses as a uuid: `null`.

When two files share a title, the first by path answers, as the index orders them. A journal's `journalDay` is its date as `yyyymmdd`, and `journal?` is `true` for a journal found by the title its date format gives.

### The tree

The blocks come from the page's text, the buffer's text when Neovim has it open. Each bullet starts a block, a `- ` line inside a code fence starts none, and a block's parent is the nearest earlier bullet with less indentation, as the live view already reads blocks. Lines before the first bullet, when any hold text, form a first block with `preBlock?: true`, as Logseq's parser makes a pre-block of the page's properties.

Each block holds `content`, its own text as `host.text` returns it; `properties`, the keys of its property lines in camel case with their values as text; `uuid`, the value of its `id::` in lower case or `null`; `children`; and `block`, its name. For the page the live view shows, whose file is the request's `source`, the server reads the text the view drew, the buffer of the editor that made the page's latest version, and the name is `{ uuid, line, version }`. For any other page the name is `{ uuid, line: null, version: null }`: the host can't edit another page yet, and a uuid on another page names no block of the open one.

Property values stay text. Logseq parses some values into sets of page names or numbers; `host.getBlockProperty` already returns text, and the two should agree.

## Risks / Trade-offs

- [A plugin written for Logseq reads `block.uuid` and gets `null` for a block with no `id::`] → The reference says so, and `block` gives a name the host accepts instead.
- [A large page makes a large answer] → The tree is built only when asked for, and only for one page per call.
- [The lookup and the live view's version can disagree for a moment when Neovim changes the page between them] → An edit with that name settles as `stale`, as every other edit with an old version does.
