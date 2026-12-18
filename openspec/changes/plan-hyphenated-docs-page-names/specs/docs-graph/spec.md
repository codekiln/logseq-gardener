## MODIFIED Requirements

### Requirement: Logseq graph in logseq-gardener-docs

`logseq-gardener-docs/` SHALL be a Logseq graph that opens in Logseq 0.10 desktop. `logseq-gardener-docs/logseq/config.edn` SHALL set `:file/name-format :triple-lowbar`, `:publishing/all-pages-public? true`, `:publishing/page-properties? true`, `:publishing/page-properties-collapsed? false`, `:feature/enable-journals? true`, `:journal/page-title-format "yyyy-MM-dd"`, `:default-home {:page "lsg"}` and `:lsg/url-safe-page-names true`. Every page SHALL be a file in `logseq-gardener-docs/pages/` named after its title, with each `/` written as `___` and `.md` added; Logseq's `contents.md` is the one file named otherwise. The repository SHALL commit `logseq-gardener-docs/pages/contents.md` and `logseq-gardener-docs/logseq/custom.css`, and `.gitignore` SHALL list `logseq-gardener-docs/logseq/bak/` and `logseq-gardener-docs/logseq/.recycle/`, so opening the graph in Logseq adds no file that git reports.

#### Scenario: Open the graph in Logseq

- **WHEN** a contributor opens `logseq-gardener-docs/` as a graph in Logseq 0.10 desktop and re-indexes it
- **THEN** Logseq shows the `lsg` page as its home page, lists every page in `logseq-gardener-docs/pages/`, and `git status` reports no new or changed file

#### Scenario: Title from the file name

- **WHEN** `lsg` loads `logseq-gardener-docs/pages/lsg___How-To___Install-with-mise.md` with `--filename-format triple-lowbar`
- **THEN** the page's title is `lsg/How-To/Install-with-mise`

### Requirement: Page titles and tags by reader need

Every page in `logseq-gardener-docs/pages/` other than `contents.md` and the kind index pages SHALL have a title in the `lsg` namespace that names its Diataxis kind: `lsg/How-To/<task>` for a how-to page, `lsg/Tutorial/<goal>` for a tutorial, `lsg/Ref/<subject>` for a reference page, and `lsg` or `lsg/<concept>` for an explanation page. Each such page SHALL carry a `tags::` page property whose value is the tag of its kind: `[[Diataxis/How-To]]`, `[[Diataxis/Tutorial]]`, `[[Diataxis/Reference]]` or `[[Diataxis/Explanation]]`. `mise run docs:check` SHALL fail when a page's kind tag is missing or does not match its title.

#### Scenario: Tag matches the title

- **WHEN** `mise run docs:check` runs on a graph where `lsg/Ref/Command-Line` carries `tags:: [[Diataxis/How-To]]`
- **THEN** the check fails and names `lsg/Ref/Command-Line` and the expected tag `[[Diataxis/Reference]]`

#### Scenario: Explanation named after its concept

- **WHEN** a page explains the parser decision
- **THEN** its title is `lsg/Parser-Adoption` and it carries `tags:: [[Diataxis/Explanation]]`

### Requirement: Kind index pages

The graph SHALL contain the pages `Diataxis`, `Diataxis/How-To`, `Diataxis/Tutorial`, `Diataxis/Reference` and `Diataxis/Explanation`. `Diataxis/Explanation` SHALL carry `alias:: [[Diataxis/Concept]]`. Each kind page SHALL say what reader need its kind serves, and its Pages tagged with section SHALL list every page of that kind, in Logseq and on the site.

#### Scenario: Index of how-to pages

- **WHEN** the site is built
- **THEN** the `Diataxis/How-To` page's Pages tagged with section lists every page whose title starts with `lsg/How-To/`

## ADDED Requirements

### Requirement: Hyphenated page names

Every page title in the graph SHALL be URL-safe as the `language-server` capability defines it: a page whose title had white space SHALL take the title with each run of white space replaced by one `-`, keeping letter case and every other character as written. An `alias::` value that names no URL MAY contain white space. A journal SHALL take its title from the graph's `yyyy-MM-dd` title format.

#### Scenario: A how-to page

- **WHEN** a contributor looks for the page that was `lsg/How To/Look Up a Page File`
- **THEN** its title is `lsg/How-To/Look-Up-a-Page-File`, its file is `logseq-gardener-docs/pages/lsg___How-To___Look-Up-a-Page-File.md`, and its site URL ends `lsg/How-To/Look-Up-a-Page-File/`

#### Scenario: A new page with a space fails CI

- **WHEN** a pull request adds `logseq-gardener-docs/pages/lsg___Ref___New Page.md`
- **THEN** `mise run docs:site` fails with a diagnostic that names `lsg/Ref/New Page` and suggests `lsg/Ref/New-Page`

#### Scenario: A journal

- **WHEN** the site is built with `logseq-gardener-docs/journals/2026_12_18.md`
- **THEN** the journal's title is `2026-12-18` and its site URL ends `2026-12-18/`

#### Scenario: An alias with a space

- **WHEN** the site is built and `lsg` carries `alias:: [[Logseq Gardener]]`
- **THEN** the build reports no diagnostic for the alias
