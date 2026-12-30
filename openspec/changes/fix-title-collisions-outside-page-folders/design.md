## Context

`load_garden` reads Markdown from every folder of the garden, as Logseq 0.10.15 does. `Garden::remove_shadowed_documents` then drops a file outside `pages/` and `journals/` whose title a page in those folders has. When two files outside them shared a title and no page had it, both stayed, and publishing stopped with `ambiguous selected title or route: README`. Logseq reads files in a fixed order and skips each later file whose page title it already holds, so it shows one page.

## Goals / Non-Goals

**Goals:**

- Publish, preview and look up the same pages Logseq shows when files outside the note folders share a title.
- Name every colliding file in the ambiguous-title error.

**Non-Goals:**

- Changing what happens when two pages in `pages/` or `journals/` share a title. Publishing still fails there, because the author maintains those pages and should rename one.

## Decisions

**Keep the file Logseq reads first, in `remove_shadowed_documents`.** The function already decides which file keeps a title for every caller: publish, preview and lookup. It now walks documents in Logseq's read order, the order block ids already use (`block_ids::parse_order`), and keeps the first file for each name, or a note-folder file when one has the name. Fixing it in one place fixes every caller. The alternative, resolving collisions inside publication selection, would leave lookup and preview disagreeing with publish.

**The language server's index applies the same rule.** `GardenIndex` builds page names on its own, from documents it keeps up to date one file at a time, so it can't call `remove_shadowed_documents`. When it rebuilds names, it walks the files outside the note folders in Logseq's read order (`block_ids::read_order`) and skips each file whose title a note-folder file or an earlier outside file already holds. A change to any outside file already rebuilds the names, so the result matches a fresh load.

**A note-folder page still wins over a file outside, even when Logseq would read the outside file first.** The existing requirement chose this so the page the author maintains wins; this change keeps it.

**Report the kept file with each skipped one.** `remove_shadowed_documents` returns `ShadowedDocument { path, kept }`, and each caller's notice names the kept file, as Logseq's warning does.

**List files in the collision error by searching the garden for the title.** The collision path runs once, at failure, so a scan of every document's title costs nothing in a normal build, and it finds every file, not just the two that met first.

## Risks / Trade-offs

- [A garden that relied on the build failing for outside-folder duplicates now builds with a notice] → The notice names both files, and this matches what Logseq shows.
