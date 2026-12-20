## Purpose

`logseq-gardener-docs/` is a Logseq graph that holds the project's documentation. A reader can open it in Logseq 0.10 desktop and read the same pages that the documentation site shows. Each page title names the reader need the page serves, following codekiln's Diataxis convention, and a check fails when Logseq's own file parser and the SDK read the graph differently.

## Requirements

### Requirement: Logseq graph in logseq-gardener-docs

`logseq-gardener-docs/` SHALL be a Logseq graph that opens in Logseq 0.10 desktop. `logseq-gardener-docs/logseq/config.edn` SHALL set `:file/name-format :triple-lowbar`, `:publishing/all-pages-public? true`, `:publishing/page-properties? true`, `:publishing/page-properties-collapsed? false`, `:feature/enable-journals? false` and `:default-home {:page "lsg"}`. Every page SHALL be a file in `logseq-gardener-docs/pages/` named after its title, with each `/` written as `___` and `.md` added; Logseq's `contents.md` is the one file named otherwise. The repository SHALL commit `logseq-gardener-docs/pages/contents.md` and `logseq-gardener-docs/logseq/custom.css`, and `.gitignore` SHALL list `logseq-gardener-docs/logseq/bak/` and `logseq-gardener-docs/logseq/.recycle/`, so opening the graph in Logseq adds no file that git reports.

#### Scenario: Open the graph in Logseq

- **WHEN** a contributor opens `logseq-gardener-docs/` as a graph in Logseq 0.10 desktop and re-indexes it
- **THEN** Logseq shows the `lsg` page as its home page, lists every page in `logseq-gardener-docs/pages/`, and `git status` reports no new or changed file

#### Scenario: Title from the file name

- **WHEN** `lsg` loads `logseq-gardener-docs/pages/lsg___How-To___Install-with-mise.md` with `--filename-format triple-lowbar`
- **THEN** the page's title is `lsg/How-To/Install-with-mise`

### Requirement: Page titles and tags by reader need

Every page in `logseq-gardener-docs/pages/` other than `contents.md` and the kind index pages SHALL have a title in the `lsg` namespace that names its Diataxis kind: `lsg/How-To/<task>` for a how-to page, `lsg/Tutorial/<goal>` for a tutorial, `lsg/Ref/<subject>` for a reference page, and `lsg` or `lsg/<concept>` for an explanation page. Each such page SHALL carry a `tags::` page property holding the tag of its kind: `[[Diataxis/How-To]]`, `[[Diataxis/Tutorial]]`, `[[Diataxis/Reference]]` or `[[Diataxis/Explanation]]`. `mise run docs:check` SHALL fail when a page's kind tag is missing or does not match its title.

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

### Requirement: Logseq outline Markdown

Every page SHALL be Logseq outline Markdown: page properties as `key:: value` lines at the top of the file, every block starting with `- `, and child blocks indented with one tab per level. A table or a fenced code block SHALL sit inside one block. A how-to, tutorial, reference or explanation page SHALL follow the page shape that codekiln's Diataxis entity page for its kind describes, leaving out empty sections. Pages converted from the parity reports and the Logseq reference boards SHALL keep the sections of their source.

#### Scenario: Outline parsed as written

- **WHEN** Logseq's file parser and `lsg` load a page with page properties, nested blocks, a table and a fenced code block
- **THEN** both find the same page properties and the same block tree, with the table and the code inside their blocks

### Requirement: Links inside and outside the graph

A link from one page to another SHALL be a page reference such as `[[lsg/Ref/Command-Line]]` to a page in the graph. A link from a page to a repository file SHALL be an `https://github.com/codekiln/logseq-gardener/blob/main/` URL, or a `tree/main/` URL for a folder. An image that a page shows SHALL live in `logseq-gardener-docs/assets/`. A repository file outside the graph that points at a page, such as a code comment or a task message, SHALL name the page's title and its file in `logseq-gardener-docs/pages/`.

#### Scenario: Link to a missing page

- **WHEN** a page links `[[lsg/Ref/Missing Page]]` and no such page exists
- **THEN** `mise run docs:check` fails and its output names the unresolved page

#### Scenario: Relative link to a repository file

- **WHEN** a page links `[help](../../src/help.rs)`
- **THEN** `mise run docs:check` fails and its output names the link

### Requirement: Data files outside the graph folder

`docs/parity/publication-speed.json`, `docs/parity/search-performance.json`, `docs/dependency-sources.json` and the files in `docs/logseq-reference/html/` SHALL stay at these paths, outside the graph folder. They SHALL create no page in `lsg` or in Logseq.

#### Scenario: Data files stay where scripts read them

- **WHEN** a contributor runs `mise run notices:check` and the site is built
- **THEN** the notices check reads `docs/dependency-sources.json`, and the built site's `lsg-site.json` lists no page made from a `.json` or `.html` file

### Requirement: Unconverted files kept out of the graph

While a Markdown file under `logseq-gardener-docs/` outside `logseq-gardener-docs/pages/` and `logseq-gardener-docs/logseq/` exists, `:hidden` in `logseq-gardener-docs/logseq/config.edn` SHALL hold an entry for that file alone, on a line of its own, written as `"/<path from logseq-gardener-docs/>"`. The pull request that converts the file SHALL delete it and remove its entry. `mise run docs:check` SHALL fail when such a file has no entry. Markdown files under `docs/`, such as the parity reports in `docs/parity/`, are outside the graph folder and need no entry; `mise run docs:check` SHALL check their relative links.

#### Scenario: Hidden until converted

- **WHEN** `logseq-gardener-docs/cli.md` exists and `:hidden` holds `"/cli.md"`
- **THEN** neither `lsg` nor Logseq loads a page from `logseq-gardener-docs/cli.md`

#### Scenario: Missing entry

- **WHEN** `logseq-gardener-docs/notes/search.md` exists and `:hidden` has no `"/notes/search.md"` entry
- **THEN** `mise run docs:check` fails and names `logseq-gardener-docs/notes/search.md`

#### Scenario: Report outside the graph

- **WHEN** `docs/parity/advanced-queries.md` links a page file that does not exist
- **THEN** `mise run docs:check` fails and names the link, and asks for no `:hidden` entry for the report

### Requirement: Logseq and lsg agree on the graph

`mise run docs:check` SHALL load the docs graph with Logseq's own file parser, at the revision that `parser:og-check` pins, and with the SDK, and SHALL fail when the two disagree about the graph's pages, titles, aliases, page references, block references or properties. Each reported difference SHALL name its file and the differing item. The check SHALL run locally and in CI without a Logseq checkout that the contributor prepares by hand.

#### Scenario: The docs graph agrees

- **WHEN** `mise run docs:check` runs on the docs graph
- **THEN** the parser check passes

#### Scenario: Deliberate mismatch

- **WHEN** the parser check runs on its test fixture, where Logseq's result and the SDK's result differ in one page's alias
- **THEN** the check fails and names the file and the alias

#### Scenario: Check in CI

- **WHEN** CI runs `mise run ci` on a fresh runner
- **THEN** the parser check runs and its result decides the job's result

### Requirement: Labeled wikilinks fixed before commit

A commit SHALL rewrite each labeled wikilink `[[Target|Label]]` in a staged graph page to `[[Target]]` and stage the rewritten page. Text inside inline code or a fenced code block SHALL stay unchanged.

#### Scenario: Commit a page with a labeled wikilink

- **WHEN** a contributor commits a page in `logseq-gardener-docs/pages/` that contains `[[lsg/Ref/Command-Line|the CLI reference]]`
- **THEN** the committed page contains `[[lsg/Ref/Command-Line]]` instead

#### Scenario: Commit a page that shows the syntax in code

- **WHEN** a contributor commits a page whose only labeled wikilink is inside backticks
- **THEN** the committed page keeps the backticked text unchanged

### Requirement: Neovim tutorials start in the reader's own setup

A tutorial page whose title starts with `lsg/Tutorial/Neovim/` SHALL give its main path in the reader's everyday LazyVim with `lsg`'s plugin installed, and in the reader's own Logseq graph or a graph the reader already has on disk. Steps that make a separate copy of LazyVim or of a graph SHALL sit in a block that carries `collapsed:: true`, or under such a block, so Logseq and the published site start them closed. `mise run docs:check` SHALL fail when such a page names `NVIM_APPNAME`, `lsg-lazyvim`, `lsg-practice` or `git worktree` outside a collapsed block, and SHALL name the page and the line.

#### Scenario: Practice graph in the main path

- **WHEN** `mise run docs:check` runs on a graph where a step of `lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/01-Install-lsg-in-a-Scratch-LazyVim` runs `git clone … ~/lsg-practice` in a block with no collapsed block above it
- **THEN** the check fails and names the page and the line

#### Scenario: Practice graph in a collapsed section

- **WHEN** the same command sits in a child of a block that carries `collapsed:: true`
- **THEN** the check passes

#### Scenario: Optional section starts closed on the site

- **WHEN** `lsg publish` publishes the documentation graph and a reader opens lesson 01
- **THEN** the optional section's heading shows and its steps are inside a closed disclosure that opens on click or keyboard

### Requirement: Recall answers start hidden

In a tutorial page whose title starts with `lsg/Tutorial/Neovim/`, each question under a block that contains `Answer from memory` SHALL be its own child block ending in `?`, with exactly one child block that carries `collapsed:: true` and has the answer under it. `mise run docs:check` SHALL fail, naming the page and the line, when the `Answer from memory` block itself contains a question or when a question block has no collapsed answer of its own.

#### Scenario: Answers next to the questions

- **WHEN** `mise run docs:check` runs on a graph where a lesson's `Answer from memory` block lists its questions and ends with "The answers are …"
- **THEN** the check fails and names the page and the line

#### Scenario: Each answer collapsed under its question

- **WHEN** each question is a child block with one child `Answer` block that carries `collapsed:: true`
- **THEN** the check passes, and the published lesson shows each question with its answer closed

### Requirement: Each lesson says where the reader is

In a tutorial page whose title starts with `lsg/Tutorial/Neovim/`, the first child of the Steps section SHALL be a block headed `Where you are` that names the folder, the program and the page the reader should have open, describes what the screen shows, and gives a way back when it doesn't match. `mise run docs:check` SHALL fail, naming the page and the line, when a Steps section opens with any other block.

#### Scenario: Steps start without orientation

- **WHEN** `mise run docs:check` runs on a graph where lesson 02's Steps section opens with `### 1. Open today's journal`
- **THEN** the check fails and names the page and the line

#### Scenario: Steps start with Where you are

- **WHEN** lesson 02's Steps section opens with `### Where you are`
- **THEN** the check passes
