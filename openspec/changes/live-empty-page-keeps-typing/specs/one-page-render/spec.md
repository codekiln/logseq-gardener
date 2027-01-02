## ADDED Requirements

### Requirement: Draw the page of a file that isn't saved yet

`PreviewSite` SHALL offer `render_unsaved_page(source, title, route, text, unsaved)`, which draws the page titled `title` at `route` that `source` makes from `text`, where `source` is a file the prepared garden has no page for, such as the Neovim buffer of a new page's file before its first save. Logseq 0.10.15 shows a new page's blocks as soon as they are typed, before the file is written ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L113-L148)).

- The bytes SHALL be those a preparation of the garden with `text` in `source` serves at `route`, as `render_text_with(source, text, unsaved)` answers for a prepared page whose file held nothing before.
- When that render would answer `PrepareAgain`, this call SHALL answer the same reason. A name for the page itself SHALL answer `PageNames`, since the prepared garden has no page for the title. A query on the page SHALL answer `Queries`, since the garden's index has no blocks for the page.
- The call SHALL answer `NotPrepared` when `source` has a page in the prepared site, when another page holds `route`, and when `text` is blank.
- A title in the garden's journal format SHALL draw a journal.

The page cases of Logseq parity:

- a page with a file: `source` has a page, so the call answers `NotPrepared`;
- a page only a link, a tag or a property value names, an alias, and a namespace parent with no file: another page holds the route, so the call answers `NotPrepared`;
- a journal with a file, or one a link names: as the two cases above; a journal with neither: drawn as a journal;
- a name in a different letter case from the page title, in the text: answers `PageNames`; an existing page's title in another spelling: answers `PageNames`, as a prepared page does, since the load order decides the title's spelling;
- a page hidden by `public:: false`: page properties, which answer `PageProperties`; by `:hidden`: the caller passes the route of the empty page, which no hidden file holds;
- the pages Logseq makes for property keys: a new key makes its page as on a prepared page; the pages Logseq creates in every graph, such as `TODO`: drawn with the title as given, as any unsaved page.

#### Scenario: A new page's text

- **WHEN** `render_empty_page("Quince")` answered `Quince/`, and `render_unsaved_page("pages/Quince.md", "Quince", "Quince/", "- ripe\n- soft\n  - with [[Apple]]\n", [])` is called
- **THEN** it answers the bytes a preparation with that text in `pages/Quince.md` serves at `Quince/`

#### Scenario: A new journal's text

- **WHEN** no file or link gives the journal of 2026-12-29 and its text is rendered at the empty journal's route
- **THEN** it answers the bytes a preparation with that text in `journals/2026_12_29.md` serves

#### Scenario: A link to a new page

- **WHEN** the text of the unsaved page `Quince` links to `[[Cherry]]`, which no page has
- **THEN** it answers the bytes a preparation with that text serves, with `Cherry` drawn as a page with no file

#### Scenario: Text that needs a preparation

- **WHEN** the text of the unsaved page `Quince` starts with `alias:: Q`, links to `[[quince]]`, or holds `{{query [[Apple]]}}`
- **THEN** it answers `PageProperties`, `PageNames` and `Queries` in turn

#### Scenario: A file with a page

- **WHEN** `render_unsaved_page` is called for `pages/Apple.md`, which has a page, or at `Banana/`, which another page holds
- **THEN** it answers `NotPrepared`
