## ADDED Requirements

### Requirement: Delete a page

The server SHALL list `lsg.deletePage` among its commands. Run with an object that holds the `textDocument` of a page of the garden, it SHALL do what Logseq 0.10.15's `delete!` does to the page's file and to the favorites ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L352-L385)):

- It SHALL move the page's file to `logseq/.recycle/`, under its path in the garden with each `/` turned into `_`, such as `logseq/.recycle/pages_Fruit___Apple.md`, replacing a file of that name, as the desktop app's `unlink` does ([`handler.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/electron/electron/handler.cljs)). A page with no file on disk SHALL keep nothing to move.
- When an entry of `:favorites` in `logseq/config.edn` equals the page's title without regard to letter case, it SHALL send the editor one `workspace/applyEdit` that takes out every such entry, as `unfavorite-page!` does, and SHALL send no edit otherwise.
- It SHALL answer with the page's `name`, `recycled`, the moved file's path in the garden or null, and `unfavorited`, whether it took the page out of the favorites.
- It SHALL write nothing in any page that links to the page, so the links stay and the page stays as a page with no file once the editor closes the buffer.
- The Contents page, a document outside the garden and a file that cannot be moved SHALL get an error and no change, as Logseq's page menu offers no Delete page on Contents.

The pages Logseq parity names: the command acts on the page of an open document, so it applies to a page with a file, a journal with a file and a page in a different letter case from its file's title, by the document's title. A page that only links, tags or a property value name, a namespace parent with no file and a journal with no file have no file to move, and a buffer of one with no file keeps nothing to move and only leaves the favorites. An alias is not a document of its own. A page hidden by `public:: false` is deleted like any other; a folder `:hidden` hides has no page the server reads. A property key's page and a page Logseq creates in every graph have no file unless a person writes one, and Contents is refused.

#### Scenario: Delete a favorite page that a journal links to

- **WHEN** `journals/2026_12_31.md` links `[[Fruit/Apple]]`, `:favorites` is `["fruit/apple" "Pie"]` and `lsg.deletePage` runs with the document of `pages/Fruit___Apple.md`
- **THEN** `pages/Fruit___Apple.md` is gone, `logseq/.recycle/pages_Fruit___Apple.md` holds its text, `:favorites` becomes `["Pie"]`, the journal is unchanged, and the answer is `{"name": "Fruit/Apple", "recycled": "logseq/.recycle/pages_Fruit___Apple.md", "unfavorited": true}`

#### Scenario: Delete a page with no file

- **WHEN** `lsg.deletePage` runs with the document of a page the editor opened without a file
- **THEN** no file moves, no edit goes to the editor, and `recycled` is null

#### Scenario: Refuse the Contents page

- **WHEN** `lsg.deletePage` runs with the document of `pages/contents.md`
- **THEN** the answer is an error and the file stays
