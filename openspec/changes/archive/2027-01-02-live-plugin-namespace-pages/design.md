## Context

Logseq 0.10.15 answers both calls from its database ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L787-L797)):

- `getPagesFromNamespace(ns)` runs [`get-namespace-pages`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1545-L1560). It finds the page whose `:block/name` is `ns` in lower case, then follows the recursive `namespace` rule ([rules.cljc](https://github.com/logseq/logseq/blob/0.10.15/deps/db/src/logseq/db/rules.cljc)), so the answer holds every page below `ns` at every level, not only its children. Each page is pulled with `:db/id`, `:block/name`, `:block/original-name`, `:block/namespace` and `:block/file`.
- `getPagesTreeFromNamespace(ns)` runs [`get-namespace-hierarchy`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1562-L1579), which groups the same pages by their namespace and answers the pages directly below `ns`, each with `:namespace/children`, every level sorted by `:block/name`. `normalize-keyword-for-json` drops a key's namespace, so a plugin reads `children`.
- Both answer an empty list for a string that names no namespace, and `null` when `ns` is missing. A page exists in the database for every namespace parent and for every name a link, tag or property value writes ([block.cljs](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L295-L318)).

`GardenIndex::namespace_tree` already lists the pages below a namespace for the `{{namespace}}` hover: at every depth, with namespace parents that have no file and names only links write, in Logseq's tree order. `host.getPage` (in `live/pages.rs`) builds Logseq's page shape.

## Goals / Non-Goals

**Goals:**

- A Logseq plugin that reads a namespace gets the pages Logseq would give it, in the live view, with no change to the plugin.
- The live view and the `{{namespace}}` hover in Neovim list the same pages.

**Non-Goals:**

- Database ids. `lsg` gives pages none, so each page's `namespace` names its parent as `{ name }`, as `host.getPage` already does for `alias`.
- A published site's host. It has no index to ask, as with `host.getPage`.

## Decisions

- **Reuse `namespace_tree`.** Both calls read `GardenIndex::namespace_tree(ns)` and differ only in shape. The flat list takes the tree's order. Logseq's flat list comes from a set and has no order, so any order matches Logseq, and the tree's order is the one a reader sees in the `{{namespace}}` hover. A new index would have to repeat the namespace-parent and link-only cases the hover already handles.
- **The page shape of `host.getPage`, plus `namespace`.** The issue asks for pages in `host.getPage`'s shape. It holds every key Logseq's pull gives except the ids, and more, so a plugin that reads `originalName` or `file.path` works. Each page also carries `namespace: { name }`, the lower-case name of its parent, so a plugin can rebuild the tree from the flat list as Logseq's `tree` does.
- **Build each page without searching every file.** `pages::find` reads every file's title for each name, so calling it for each page of a large namespace reads every file once per page. A page whose file's title is the row's name is built from that file. A page with no file, such as a namespace parent or a link-only name, takes the spelling `namespace_tree` already gives its row. Only an alias, or a title several files share, goes through `pages::find`, so each gets the answer `host.getPage` gives. A try on a copy of logseq-encode-garden checked that its largest namespace answers well inside the route's time limit.
- **One route for both calls.** `GET /_lsg/live/namespace?name=…&tree=1` answers `{ pages }` behind the live view's token, as `/_lsg/live/page` does. A separate route keeps this change out of the page route's lines, which sibling pull requests also touch.

## Risks / Trade-offs

- [A property key with `/` in it makes a namespaced page in Logseq, which `namespace_tree` does not list] → Logseq gardens rarely write such keys; the spec says so, and an issue can follow if a garden needs it.
- [A namespace with thousands of pages makes a large answer] → The answer is built once per call from the in-memory index; Logseq's own call answers the same size.
