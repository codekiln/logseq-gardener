## ADDED Requirements

### Requirement: Answer a page's page graph

The server SHALL list `lsg.pageGraph` among its commands. Run with an object that holds a `textDocument` and an optional `journals` flag, it SHALL answer with the page's `name` and its `pages`: every page in the page's page graph other than the page itself, as Logseq 0.10.15's `build-page-graph` picks them ([`graph.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/graph.cljs)): the pages the page's blocks and properties name, with the namespace parents of those names, the pages in its `tags::`, and the pages whose blocks name it. Without `journals`, a journal that only names the page SHALL be left out, on a journal page too, as Logseq's Show Journals switch is off at first and `get-pages-that-mentioned-page` then leaves out every journal ([`model.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1201-L1225)). Each page SHALL carry `name`, the `uri` of its file or of the file Logseq would create, `exists`, `to` when the page names it, `from` when it names the page, `tag` when it is in the page's `tags::`, and `journal` for a journal. Pages SHALL be sorted by name without regard to letter case. A document outside the garden SHALL get null.

The pages Logseq parity names:

- a page with a file is listed with `exists` true;
- a page that only links name, a page that only tags name and a page that only a property value names are listed with `exists` false;
- an alias that the page links to is listed as the page it names;
- a namespace parent with no file is listed when the page names a page under it;
- a journal with a file and a journal without one are listed by their journal title;
- on a journal page, the journals that name it are listed only with `journals`;
- a name in a different letter case from the page's title is listed once, by the title;
- a page in a folder that `:hidden` in `logseq/config.edn` hides is not read, as Logseq does not read it, so a link to it lists it as a page that only links name; `public:: false` hides nothing in the app, so such a page is listed;
- property keys are listed as pages, as Logseq's graph draws them, and the built-in pages, such as `TODO`, are listed when a block names them.

#### Scenario: Both directions

- **WHEN** `pages/Apple.md` holds `- [[Fruit]] is sweet`, `pages/Pie.md` holds `- made of [[Apple]]`, and a client runs `lsg.pageGraph` on `pages/Apple.md`
- **THEN** the answer lists `Fruit` with `to` true and `from` false, and `Pie` with `from` true and `to` false

#### Scenario: A page only a link names

- **WHEN** `pages/Apple.md` holds `- [[Orchard]]` and no file is titled `Orchard`
- **THEN** the answer lists `Orchard` with `exists` false and the `uri` of `pages/Orchard.md`

#### Scenario: Tags

- **WHEN** `pages/Apple.md` starts with `tags:: Plant`
- **THEN** the answer lists `Plant` with `tag` true

#### Scenario: Journals that name the page

- **WHEN** `journals/2026_12_01.md` holds `- ate an [[Apple]]` and a client runs `lsg.pageGraph` on `pages/Apple.md`, first without `journals`, then with `journals` true
- **THEN** the first answer leaves out `Dec 1st, 2026`, and the second lists it with `from` and `journal` true

#### Scenario: A namespace parent with no file

- **WHEN** `pages/Apple.md` holds `- [[Fruit/Citrus]]` and no file is titled `Fruit`
- **THEN** the answer lists `Fruit/Citrus` and `Fruit`, each with `to` true

#### Scenario: Another letter case

- **WHEN** `pages/Pie.md` holds `- [[apple]]` and a client runs `lsg.pageGraph` on `pages/Apple.md`
- **THEN** the answer lists `Pie` once with `from` true

#### Scenario: A journal's page graph

- **WHEN** `journals/2026_12_02.md` holds `- after [[Dec 1st, 2026]]` and a client runs `lsg.pageGraph` on `journals/2026_12_01.md` without `journals`
- **THEN** the answer leaves out `Dec 2nd, 2026`
