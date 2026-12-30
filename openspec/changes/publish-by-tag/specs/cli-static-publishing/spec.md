## MODIFIED Requirements

### Requirement: Explicit SDK-backed publishing

lsg publish SHALL accept required --graph and --output native filesystem paths, required --filename-format legacy|triple-lowbar, repeated UTF-8 --include and --exclude namespace roots, and repeated UTF-8 --include-tag tags. It SHALL accept an optional UTF-8 --homepage logical page selector, an optional --journals flag and an optional --include-all flag, and pass them to the SDK; the requirement "Publish every page and journal" defines --include-all and the requirement "Publish pages by tag" defines --include-tag. It SHALL delegate selection and publication to the SDK, preserving its exclusion and fresh-output protections.

#### Scenario: Publish selected content

- **WHEN** a caller publishes a garden containing selected links and assets plus excluded page, block and asset sentinels
- **THEN** the output contains selected navigation and assets, excludes sentinel content, and all source bytes remain unchanged

#### Scenario: Native filesystem arguments

- **WHEN** a caller supplies a native OS path that is not UTF-8
- **THEN** publication uses that path successfully and reports a display representation

#### Scenario: Publish a selected homepage
- **WHEN** a caller supplies --homepage identifying a unique selected visible page title or alias
- **THEN** the SDK generates that page as index.html with a separate page index and retains ordinary routes

#### Scenario: Publish journals
- **WHEN** a caller supplies --journals
- **THEN** the SDK publishes the garden's journals and their feed according to the published-journals capability

## ADDED Requirements

### Requirement: Publish pages by tag

lsg publish SHALL accept a repeatable --include-tag TAG option. The SDK SHALL select each page whose leading `tags::`, the last `tags::` property of its first block read as Logseq reads it, names a page with the same lookup key as TAG, ignoring letter case as Logseq's "Pages tagged with" query does ([`get-tag-pages` in Logseq 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L78-L89)). A tag that names an alias of TAG's page, and a TAG that names an alias, SHALL select the same pages as the page's title; when a name is the title of one page and an alias of another, the title SHALL win. This SHALL follow lsg's published "Pages tagged with" section, which resolves aliases, where Logseq's own list does not. Tag selection SHALL add to the pages --include roots select, SHALL change nothing beside --include-all, and SHALL lose to --exclude. A tag SHALL select neither the namespace descendants of a tagged page nor the tag page itself unless that page is tagged too. Journals SHALL stay governed by --journals. Pages withheld by the public-page and private-property rules SHALL stay withheld and counted. An --include-tag value with an empty segment, whitespace at either end of a segment or a control character SHALL fail with exit 2 before output is created, naming the option and position without the text.

The page cases of `.claude/rules/logseq-parity.md` apply as follows. A page that only links, tags or property values name has no file and so no `tags::` of its own: no tag selects it, though it can be the tag. A namespace parent with no file has no tags; it is still written when a page under it is published. `:hidden` in `logseq/config.edn` names files and folders Logseq skips, which lsg already leaves out of the garden, so it changes nothing here. The pages Logseq makes for property keys and the pages it creates in every graph, such as `TODO`, have no file and carry no tags; a page tagged `TODO` is selected by `--include-tag TODO` like any other tag.

#### Scenario: Pages with a file carrying the tag

- **WHEN** a caller publishes a garden holding `Foods/Fruits/Apple` and `Recipes/Pie`, each with `tags:: [[lsg/Example]]`, and `Notes` without the tag, using --include-tag lsg/Example
- **THEN** `Foods/Fruits/Apple` and `Recipes/Pie` are published and `Notes` is not

#### Scenario: Tag page without a file

- **WHEN** the garden has no file for `lsg/Example`
- **THEN** --include-tag lsg/Example still selects the pages tagged with it

#### Scenario: Letter case

- **WHEN** a caller uses --include-tag LSG/example and a page has `tags:: [[lsg/Example]]`, and another has `tags:: lsg/EXAMPLE`
- **THEN** both pages are published

#### Scenario: A tag written as an alias

- **WHEN** `pages/lsg___Example.md` has `alias:: Sample`, a page has `tags:: Sample`, and a caller uses --include-tag lsg/Example
- **THEN** that page is published, and --include-tag Sample publishes the same pages

#### Scenario: An alias that is another page's title

- **WHEN** `lsg/Example` has `alias:: Sample`, the garden also has `pages/Sample.md`, and a page has `tags:: Sample`
- **THEN** --include-tag lsg/Example does not select that page, and --include-tag Sample does

#### Scenario: A tagged page with an alias

- **WHEN** a page with `alias:: Pomme` has `tags:: [[lsg/Example]]`
- **THEN** --include-tag lsg/Example publishes the page once, at its title

#### Scenario: Tag beside a namespace root

- **WHEN** a caller uses --include Notes --include-tag lsg/Example
- **THEN** `Notes`, its descendants and the tagged pages are published

#### Scenario: Exclusion wins

- **WHEN** a caller uses --include-tag lsg/Example --exclude Recipes
- **THEN** `Recipes/Pie` is not published and `Foods/Fruits/Apple` is

#### Scenario: Only the tagged page

- **WHEN** `Foods/Fruits` is tagged and `Foods/Fruits/Apple` under it is not
- **THEN** --include-tag lsg/Example publishes `Foods/Fruits` and not `Foods/Fruits/Apple`, and writes the namespace page `Foods`

#### Scenario: A tag on a later block

- **WHEN** a page's first block has no `tags::` and a later block has `tags:: [[lsg/Example]]`
- **THEN** --include-tag lsg/Example does not select the page

#### Scenario: Journals

- **WHEN** a journal with a file has `tags:: [[lsg/Example]]` and a caller uses --include-tag lsg/Example without --journals
- **THEN** the journal is skipped, and with --journals it is published as every journal is, tagged or not

#### Scenario: Withheld tagged page

- **WHEN** a page with `tags:: [[lsg/Example]]` is marked `public:: false`
- **THEN** --include-tag lsg/Example withholds it and counts it in withheld_pages

#### Scenario: Invalid tag

- **WHEN** a caller supplies --include-tag with the value `lsg//Example`
- **THEN** lsg exits 2 with an error naming the include-tag selector and its position, and creates no output
