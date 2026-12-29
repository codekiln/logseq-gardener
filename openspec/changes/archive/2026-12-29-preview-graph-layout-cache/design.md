## Context

`lsg preview` prepares the garden again after every change and starts the graph threads, `graph::Pending`, the first time a client asks for a graph file in each preparation. Each start lays the graph out from scratch, about eleven seconds on a copy of logseq-encode-garden. `lsg publish` already has a cache for this: `cached_layout` in `crates/logseq-gardener-sdk/src/site/graph_layout.rs` names a file by a hash of the graph's titles, edges and forces, and `SiteOptions::layout_cache` says which folder holds it. The preview leaves `layout_cache` at `None`, and the live-page-preview specification says the preview writes no file.

## Goals / Non-Goals

**Goals:**

- Opening the graph view after an edit that changes no page or link answers without a new layout.
- Opening the graph view in a new `lsg preview` run on an unchanged garden answers without a new layout.
- The preview writes nothing inside the garden, and the cache stays small without anyone cleaning it.

**Non-Goals:**

- Reusing part of a layout after a link changes, such as starting from the old positions. Positions come from a fixed seed so the same garden gives the same graph; a warm start would break that.
- Caching each page's graph data, `_graph/p/….json`. It depends on more than the layout's inputs, and at about two seconds it costs much less than the layout.
- A setting to turn the cache off. Removing the folder is enough, and the cache changes no answer.

## Decisions

### Keep the layout in the user's cache directory

The preview passes `<cache>/lsg/graph-layout` as `SiteOptions::layout_cache`, where `<cache>` is `$XDG_CACHE_HOME` when it is set to an absolute path, otherwise `$HOME/.cache`, and on Windows `%LOCALAPPDATA%`. When none of these is set, the preview passes `None` and lays out every time, as today.

The file name is already a hash of everything the layout depends on, so one folder serves every garden and every worktree safely, and a worktree of the same garden reuses the main checkout's layout.

This follows the command-line tools codekiln uses every day, such as uv and pre-commit, which keep caches under `~/.cache` on macOS too rather than `~/Library/Caches`, and it honours `XDG_CACHE_HOME` when it is set, and otherwise uses the same `~/.cache` that codekiln's dotfiles fall back to. It keeps to [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md): the cache works with no setting.

Alternatives considered:

- **Keep the layout in the preview's memory only.** It keeps the promise to write no file and covers an edit during one run, but every new run, such as each Neovim session that starts `:Lsg preview`, pays the full layout again. That first open is the one a person notices most.
- **A folder inside the garden, such as `logseq/.lsg-cache/`.** Git would show it in every garden unless each garden ignores it, and the preview's promise not to touch the garden would break.
- **The platform cache folder from the `dirs` crate (`~/Library/Caches` on macOS).** It adds a dependency, and it puts the cache in `~/Library/Caches` on macOS, apart from the other command-line tools' caches.

### Keep at most 16 layout files, most recently used first

Each change to a link makes a new hash and so a new file of 8 bytes for each node in the graph, one per layout and two for a garden with journals. On a copy of logseq-encode-garden each file holds about 170 KB. Without a limit the folder grows with every edit. After writing a new file, `cached_layout` removes the oldest `graph-layout-*.bin` files by modification time until 16 remain, and it sets a reused file's modification time to now so a layout in use is unlikely to be the oldest. It also removes partial files that a writer which stopped left behind more than ten minutes ago. Sixteen covers both layouts of a few gardens and a few recent states of each, and stays under about 3 MB for a garden that size.

The limit lives in `cached_layout`, so `lsg publish` callers that pass a `layout_cache` get it too. No command-line option sets that folder today, so no published site changes.

### A cache that fails changes nothing

Reading, writing, touching and removing are each allowed to fail silently, as `cached_layout` already treats writes. A failure only means the next preparation lays the graph out again. A file whose length does not match the node count is ignored, as today.

## Risks / Trade-offs

- [Two `lsg preview` runs write the same layout at once] → each writes its own `.partial` file and renames it into place, as `cached_layout` already does; the rename is atomic on one file system, and both files hold the same bytes. The partial name gains the process id and a count, so two writers never share one partial file.
- [Pruning removes a file another run is about to read] → that run lays the graph out again; nothing breaks.
- [The preview now writes outside the garden] → only into a folder named for `lsg` under the user's cache directory, which tools may delete at any time. The specification states it.
- [Tests would write into the real cache] → the preview tests set `XDG_CACHE_HOME` to a folder inside each test's fixture.

## Migration Plan

Nothing to migrate. The first open of the graph view after upgrading lays the graph out and writes the cache.

## Open Questions

None.
