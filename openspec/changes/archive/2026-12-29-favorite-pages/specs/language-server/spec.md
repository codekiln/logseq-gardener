## ADDED Requirements

### Requirement: Answer the garden's favorites

The server SHALL list `lsg.favorites` among its commands. Run with an optional object that holds a `textDocument`, it SHALL answer with `pages`, the favorites that Logseq 0.10.15's left sidebar lists ([`container.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/container.cljs#L202-L227)): the strings of the top-level `:favorites` vector in `logseq/config.edn`, in their order, each name once without regard to letter case, and only a name that names a page. Each page SHALL carry `name`, the `uri` of its file or of the file Logseq would create, and `exists`. With a `textDocument` of a page of the garden, the answer SHALL also hold `page`, with the page's `name` and `favorite`, true when `:favorites` holds the name without regard to letter case, as Logseq's `toggle-favorite!` compares them; for a document outside the garden `page` SHALL be null. The server SHALL read the editor's buffer of `logseq/config.edn` when the editor has it open, and the file otherwise. The command SHALL write nothing.

The pages Logseq parity names:

- a page with a file is listed by its title, with `exists` true;
- a page that only links name, a page that only tags name and a page that only a property value names are listed with `exists` false, because Logseq keeps a page for each;
- an alias is listed under the alias's own spelling, with the `uri` of the page it names;
- a namespace parent with no file is listed, because Logseq keeps a page for it;
- a journal with a file is listed by its journal title, and a journal without a file only when a page names it;
- a name in a different letter case from the page's title is listed once, by the title;
- a page in a folder that `:hidden` in `logseq/config.edn` hides is not read, as Logseq does not read it, so it is listed only when a page names it; `public:: false` hides nothing in the app, so such a page is listed;
- a property key is listed, and so is a page Logseq creates in every graph, such as `Contents`, because Logseq keeps both pages;
- a name that names no page is left out, as Logseq leaves out a favorite with no page, and so is an entry that is not a string.

#### Scenario: List each kind of page

- **WHEN** `:favorites` holds `"fruit/apple"`, a name only a link writes, an alias, a namespace parent, a journal title, `"Contents"`, a property key, `"Nowhere"` and `"FRUIT/APPLE"`
- **THEN** the answer lists `Fruit/Apple` once, the linked name with `exists` false, the alias in its own spelling, the namespace parent, the journal, `Contents` and the property key, in the setting's order, and leaves out `Nowhere`

#### Scenario: Say whether the page is a favorite

- **WHEN** `lsg.favorites` runs with the document of `Fruit/Apple` and `:favorites` holds `"fruit/apple"`
- **THEN** `page` is `{"name": "Fruit/Apple", "favorite": true}`

### Requirement: Add the page to the favorites or take it out

The server SHALL list `lsg.toggleFavorite` among its commands. Run with an object that holds the `textDocument` of a page of the garden, it SHALL send the editor one `workspace/applyEdit` to `logseq/config.edn`, with the open buffer's version when the editor has the file open, and answer with the page's `name` and `favorite`, whether the page is now a favorite. The edit SHALL do what Logseq 0.10.15's `toggle-favorite!` does ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L312-L350)): when an entry of `:favorites` equals the page's title without regard to letter case, it SHALL take out every such entry; otherwise it SHALL put the title first in the vector, where `favorite-page!` puts it. When the setting is missing, or is not a vector, the edit SHALL write `:favorites ["title"]`, at the end of the map or in place of the old value. The edit SHALL leave the rest of the file as written, comments and other entries included. A document outside the garden, and a `logseq/config.edn` that does not read as one EDN map, SHALL get an error and no edit.

#### Scenario: Add a page

- **WHEN** `:favorites` is `["Pie"]` and `lsg.toggleFavorite` runs in `pages/Fruit___Apple.md`
- **THEN** `:favorites` becomes `["Fruit/Apple" "Pie"]`, the comments in the file stay, and the answer is `{"name": "Fruit/Apple", "favorite": true}`

#### Scenario: Take a page out

- **WHEN** `:favorites` is `["apple" "Pie" "APPLE"]` and the command runs in the page `Apple`
- **THEN** `:favorites` becomes `["Pie"]` and the answer's `favorite` is false

#### Scenario: Add the setting

- **WHEN** `logseq/config.edn` has no `:favorites` and the command runs in the page `Apple`
- **THEN** `:favorites ["Apple"]` is added at the end of the map
