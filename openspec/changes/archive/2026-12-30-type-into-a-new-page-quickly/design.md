## Context

Measured on 2026-12-29 on logseq-encode-garden, about 16,000 page names, with a release build of main at `c6c842b5`. A script opened a new, empty page with no file, typed `- [[mi` one character at a time, and timed each change and the completion request after it.

| Keystroke | Change applied | Completion request |
| --- | --- | --- |
| `-` | 75 ms | under 1 ms |
| `- [` | 72 ms | under 1 ms |
| `- [[` with `]]` after it | under 1 ms | 230 ms |
| each later keystroke | under 1 ms | 2 ms |

Timing the server's parts showed where the time went:

- The first keystroke makes the buffer a page with a title, and `- [` makes the page no longer empty, which changes how an alias of its title resolves. Each change rebuilt the name index and the namespace index from every document: about 75 ms each.
- Each rebuild also cleared completion's cached page names. Building that list again took about 230 ms, of which 175 ms went to finding the names only links write, and 40 ms to building the search over all names.

The server already keeps the names a buffer writes out of the cached list and adds them on each request, which is why later keystrokes stay fast. The cached list still held each open buffer's title, so a buffer's first keystroke cleared it.

## Goals / Non-Goals

**Goals:**

- The first keystroke in a new page, and the first page name completion after it, take about as long as any later keystroke.
- `mise run lsp:typing` fails when that path slows down again.

**Non-Goals:**

- Make opening a page as fast as typing in it. Opening a page still builds completion's list again, about 240 ms on this garden, before the person types.

## Decisions

### Update the name index one document at a time

When a document's title, aliases, journal date or emptiness changes, the index takes that document's old entries out of the name index and the namespace index and adds its new ones, instead of rebuilding both from every document. The namespace index could already replace one entry. The name index gains a `remove` that undoes `insert` and `insert_journal`.

A file outside the note folders gives a page only when no note has its title, so a change that touches such a file, or a title one of them has, still rebuilds both indexes. A person rarely edits such a file, and a new page in the pages folder has no reason to share its title, so typing in a page keeps the fast path.

The existing test that compares the index with a fresh load after each file change covers the new path, with steps added for a file outside the note folders.

### Leave open buffers out of completion's cached list, and add them on each request

Completion's cached list now describes the garden as if its open buffers were not in it: their titles, aliases and namespace parents are left out, as the names they write already were. A link-only name is a page name that links, tags or property values write but no file holds; in the cached list a written name counts as link-only when only an open buffer answers to it. Each request adds the buffers' titles, aliases and namespace parents, then the names only they write. When a buffer's name and a cached name have the same letters, the request keeps the one the full list would have kept, in the order titles, aliases, namespace parents, built-in pages, link-only names and property pages, and hides the other from the search.

A change to an open buffer's title then leaves the cached list in place. The list is built again only when the set of open buffers changes, as before, or when a document without a buffer changes its names.

The other way considered was to patch the cached list in place when a buffer's title changes. That needs the search over names to support inserting and removing entries, and has to undo link-only names a title replaced. Adding the buffers' names on each request reuses the path written names already take, and costs work in proportion to the open buffers, not to the garden.

A test types the first character into new pages in buffers and checks that completion keeps its cached list and offers the same names, with the same kinds, as a garden where those pages are saved files.

### Guard the path in `mise run lsp:typing`

The typing check opens a new, empty page for each repeat, types `- [[mise file task` from its first character with the brackets an editor's auto-pairing adds, and fails when one keystroke, the change and the completion request together, takes over 50 ms, the slowest-request budget for page names. Its requests also count toward the page name budgets. Against main at `c6c842b5` the check fails with a 233 ms keystroke; with this change its slowest keystroke is under 3 ms.

## Risks / Trade-offs

- A page name request now builds a small list from the open buffers each time. With a few buffers open this costs well under a millisecond; a person with hundreds of buffers open would pay more on each request.
- Property key pages come from the cached list, which an open buffer's edits leave in place. Before this change, editing a property line in a buffer already left that list stale; now a change to the buffer's title does too, so a property key page the new title answers to can stay in the menu until the buffer closes. Typing the title of a property key's page into a new page is rare, and closing the buffer corrects it.
