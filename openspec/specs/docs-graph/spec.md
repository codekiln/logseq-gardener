## Purpose

`logseq-gardener-docs/` is a Logseq graph that holds the project's documentation. A reader can open it in Logseq 0.10 desktop and read the same pages that the documentation site shows. Each page title names the reader need the page serves, following codekiln's Diataxis convention, and a check fails when Logseq's own file parser and the SDK read the graph differently.

## Requirements

### Requirement: Logseq graph in logseq-gardener-docs

`logseq-gardener-docs/` SHALL be a Logseq graph that opens in Logseq 0.10 desktop. `logseq-gardener-docs/logseq/config.edn` SHALL set `:file/name-format :triple-lowbar`, `:publishing/all-pages-public? true`, `:publishing/page-properties? true`, `:publishing/page-properties-collapsed? false`, `:feature/enable-journals? true`, `:journal/page-title-format "yyyy-MM-dd"`, `:default-home {:page "lsg"}` and `:lsg/url-safe-page-names true`. Every page SHALL be a file in `logseq-gardener-docs/pages/` named after its title, with each `/` written as `___` and `.md` added; Logseq's `contents.md` is the one file named otherwise. The repository SHALL commit `logseq-gardener-docs/pages/contents.md` and `logseq-gardener-docs/logseq/custom.css`, and `.gitignore` SHALL list `logseq-gardener-docs/logseq/bak/` and `logseq-gardener-docs/logseq/.recycle/`, so opening the graph in Logseq adds no file that git reports.

#### Scenario: Open the graph in Logseq

- **WHEN** a contributor opens `logseq-gardener-docs/` as a graph in Logseq 0.10 desktop and re-indexes it
- **THEN** Logseq shows the `lsg` page as its home page, lists every page in `logseq-gardener-docs/pages/`, and `git status` reports no new or changed file

#### Scenario: Title from the file name

- **WHEN** `lsg` loads `logseq-gardener-docs/pages/lsg___How-To___Install-with-mise.md` with `--filename-format triple-lowbar`
- **THEN** the page's title is `lsg/How-To/Install-with-mise`

### Requirement: Page titles and tags by reader need

Every page in `logseq-gardener-docs/pages/` SHALL have a title in the `lsg` namespace that names its Diataxis kind: `lsg/How-To/<task>` for a how-to page, `lsg/Tutorial/<goal>` for a tutorial, `lsg/Ref/<subject>` for a reference page, and `lsg` or `lsg/<concept>` for an explanation page. `contents.md`, the kind index pages and the book's example pages are exempt, and an example page carries `tags:: [[lsg/Example]]` in place of a kind tag. Each page with a kind title SHALL carry a `tags::` page property holding the tag of its kind: `[[Diataxis/How-To]]`, `[[Diataxis/Tutorial]]`, `[[Diataxis/Reference]]` or `[[Diataxis/Explanation]]`. `mise run docs:check` SHALL fail when a page's kind tag is missing or does not match its title.

#### Scenario: Tag matches the title

- **WHEN** `mise run docs:check` runs on a graph where `lsg/Ref/Command-Line` carries `tags:: [[Diataxis/How-To]]`
- **THEN** the check fails and names `lsg/Ref/Command-Line` and the expected tag `[[Diataxis/Reference]]`

#### Scenario: Explanation named after its concept

- **WHEN** a page explains the parser decision
- **THEN** its title is `lsg/Parser-Adoption` and it carries `tags:: [[Diataxis/Explanation]]`

#### Scenario: Example page of the book

- **WHEN** `mise run docs:check` runs on a graph where `Foods/Fruits/Apple` carries `tags:: [[lsg/Example]]` and no kind tag
- **THEN** the kind-tag check passes that page

#### Scenario: Page outside lsg without the example tag

- **WHEN** `mise run docs:check` runs on a graph where `Foods/Fruits/Cherry` carries no `tags::` property
- **THEN** the check fails, names the page, and says it needs a title that names its kind or the tag `[[lsg/Example]]`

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

In a tutorial page whose title starts with `lsg/Tutorial/Neovim/`, each question under a block that contains `Answer from memory` SHALL be its own child block that ends in `? #card`, carries `collapsed:: true`, and has the answer in the blocks nested under it, so each question is a Logseq flashcard folded over its answer. `mise run docs:check` SHALL fail, naming the page and the line, when the `Answer from memory` block itself contains a question or when a question block is not such a card.

#### Scenario: Answers next to the questions

- **WHEN** `mise run docs:check` runs on a graph where a lesson's `Answer from memory` block lists its questions and ends with "The answers are …"
- **THEN** the check fails and names the page and the line

#### Scenario: A question with its answer in a separate Answer block

- **WHEN** a question block ends in `?` and its answer sits under a child `Answer` block that carries `collapsed:: true`
- **THEN** the check fails and names the question's line

#### Scenario: Each question a card folded over its answer

- **WHEN** each question is a child block ending in `? #card`, with `collapsed:: true` and its answer nested under it
- **THEN** the check passes, the published lesson shows each question as a card with its answer closed, and the book's deck holds the question

### Requirement: Each lesson says where the reader is

In a tutorial page whose title starts with `lsg/Tutorial/Neovim/`, the first child of the Steps section SHALL be a block headed `Where you are` that names the folder, the program and the page the reader should have open, describes what the screen shows, and gives a way back when it doesn't match. `mise run docs:check` SHALL fail, naming the page and the line, when a Steps section opens with any other block.

#### Scenario: Steps start without orientation

- **WHEN** `mise run docs:check` runs on a graph where lesson 02's Steps section opens with `### 1. Open today's journal`
- **THEN** the check fails and names the page and the line

#### Scenario: Steps start with Where you are

- **WHEN** lesson 02's Steps section opens with `### Where you are`
- **THEN** the check passes

### Requirement: Home page leads with the LazyVim Logseq book

The docs graph's home page, `lsg`, SHALL open by saying what Logseq Gardener is: a set of tools for Logseq knowledge gardens, among them a Neovim plugin for LazyVim and a command-line tool. Its `Get Started` section SHALL link `lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers` first and say who the book is for. The same section SHALL link `lsg/How-To/Install-with-mise`, so a reader who arrives at the site's home page can install `lsg` from there.

#### Scenario: Reader opens the docs site

- **WHEN** `mise run docs:site` publishes the docs graph and a reader opens the site's home page
- **THEN** the first link under `Get Started` opens the LazyVim Logseq book, before any section about the command line

#### Scenario: Home page shows how to install

- **WHEN** a reader opens `lsg.md`
- **THEN** `lsg.md` has a `Get Started` heading with the link `[[lsg/How-To/Install-with-mise]]` under it

### Requirement: The book opens with why Logseq and Neovim

The landing page `lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers` SHALL open, before any lesson list or reading instructions, with what logseq-gardener is and who the book is for, then sections that say why Logseq is special, why the reader should care and why Neovim makes it possible. The sections SHALL use codekiln's examples from [Issue #1201 · Open the docs site with the LazyVim Logseq book, and open the book with why Logseq and Neovim](https://github.com/codekiln/logseq-gardener/issues/1201): the pages `[[Foods/Fruits/Apple]]` and `[[Foods/Fruits/Banana]]` and their files next to each other in `pages/`, blocks nested under blocks, and Markdown that reads well as text. Each mention of a page in the `Foods/Fruits` namespace SHALL be a `[[link]]` to a real page of the docs graph, so a reader can open it with `gd`. The same pages SHALL serve as both examples of nesting: a listing of their files in `pages/` shows how a page name nests under its namespace, and the text of `Foods/Fruits/Apple` shows how a block nests under another block. "Why Neovim" SHALL link the term page `lsg/Language-Server` without naming the program `lsg lsp`, and that page SHALL say how the plugin, Lua code in Neovim, differs from the language server, a separate program that reads the graph and answers Neovim's requests. The first time the landing page names a block, a namespace, a graph or Logseq's Markdown, it SHALL link the term's page: `lsg/Block`, `lsg/Namespace`, `lsg/Graph` or `lsg/Logseq-Markdown`.

This requirement decides no page that `lsg` knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

#### Scenario: Reader opens the book

- **WHEN** a reader opens the book's landing page
- **THEN** the page's sections start with "What This Is", "Why Logseq", "Why You'd Care" and "Why Neovim", in that order, before "Read the Lessons Beside Your Editor"

#### Scenario: Terms link their pages

- **WHEN** the landing page first names a namespace, a block, a graph and Logseq's Markdown
- **THEN** each name links `lsg/Namespace`, `lsg/Block`, `lsg/Graph` and `lsg/Logseq-Markdown`, and each of those pages exists in the docs graph

#### Scenario: Why Neovim links the language server term

- **WHEN** a reader reads "Why Neovim"
- **THEN** the section links `lsg/Language-Server` once and does not name `lsg lsp`, and `lsg/Language-Server` says the plugin adds keymaps, commands and settings inside Neovim while `lsg lsp` answers completion, `gd`, `K` and `gr`

### Requirement: The docs graph holds the book's Foods/Fruits example pages

The docs graph SHALL contain the pages `Foods/Fruits`, `Foods/Fruits/Apple`, `Foods/Fruits/Banana` and `Foods/Fruits/Cherry`, the example namespace the book's landing page links. Each example page SHALL carry `tags:: [[lsg/Example]]`, and its first block SHALL say it is an example for the book and link `[[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]]`. `mise run docs:check` SHALL fail, naming the page, when a page tagged `[[lsg/Example]]` lacks that link in its first block. The page `lsg/Example` SHALL explain what an example page is, and the "Pages tagged with lsg/Example" list at its foot SHALL name every example page, in Logseq and on the site. `Foods/Fruits/Apple` SHALL have short blocks nested at least two levels deep.

The example pages are ordinary pages with files, so `lsg` treats them as Logseq 0.10.15 does any page with a file: `[[` completion offers them, and `mise run parity:pages` compares them with Logseq like every other page. `Foods`, their namespace parent, has no file and is a page as any namespace parent is. The other page cases of the Logseq parity rule are unchanged by these pages and do not apply.

#### Scenario: Example page without the book link

- **WHEN** `mise run docs:check` runs on a graph where `Foods/Fruits/Cherry` carries `tags:: [[lsg/Example]]` and its first block is `- Cherry`
- **THEN** the check fails and names `Foods___Fruits___Cherry.md`

#### Scenario: Completion offers the example pages

- **WHEN** a reader in the docs graph types `[[Foods/Fr` in Neovim with `lsg`'s plugin
- **THEN** the completion menu lists `Foods/Fruits`, `Foods/Fruits/Apple`, `Foods/Fruits/Banana` and `Foods/Fruits/Cherry`

### Requirement: Hyphenated page names

Every page title in the graph SHALL be URL-safe, as [Warn about a page name that is not URL-safe](../language-server/spec.md#requirement-warn-about-a-page-name-that-is-not-url-safe) defines it, and SHALL join its words with `-`. A title MAY use capital letters, as `lsg/How-To/Look-Up-a-Page-File` does. An `alias::` value MAY contain white space, because the site gives an alias no URL of its own. A journal SHALL take its title from the graph's `yyyy-MM-dd` title format.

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

### Requirement: LazyVim Logseq book in two parts

The LazyVim Logseq book SHALL have two parts, in this order. In **Navigate**, the reader moves around pages that already exist, starting with the lesson pages themselves in the docs graph, and changes no file. In **Write**, the reader writes in their own garden, or in an optional practice copy of the docs graph. No Navigate step SHALL depend on a page that the reader created. The book's landing page SHALL list every lesson under its part and say which reading layout each part uses.

#### Scenario: A Navigate lesson uses only existing pages

- **WHEN** `mise run nvim:first-session` rehearses a Navigate lesson on an unchanged copy of the docs graph
- **THEN** every link the lesson asks the reader to preview or follow resolves to a page with a file
- **AND** no file in the graph changes

#### Scenario: The landing page lists the whole book

- **WHEN** a reader opens the book's landing page
- **THEN** it lists each lesson, written or planned, under Navigate or Write
- **AND** it says which reading layout each part uses

### Requirement: Each lesson owns what it teaches

Each keymap, command and setup step that the book teaches SHALL belong to exactly one lesson. The book plan page SHALL list, for each lesson, what it owns. A later lesson that uses something SHALL name it and link the lesson that owns it, without repeating the steps. Every keymap in the plugin's default `keys` table and every `:Lsg` subcommand SHALL be owned by one lesson or listed on the book plan page as outside the book, with the reason.

#### Scenario: A keymap no lesson owns

- **WHEN** the plugin adds a keymap to its default `keys` table and no lesson or out-of-scope entry on the book plan page names it
- **THEN** `mise run docs:check` fails and names the keymap

#### Scenario: Two lessons own one keymap

- **WHEN** the book plan page lists the same keymap under two lessons
- **THEN** `mise run docs:check` fails and names the keymap and both lessons

#### Scenario: A later lesson uses an earlier keymap

- **WHEN** a Write lesson needs `gd`, which the first Navigate lesson owns
- **THEN** the step names `gd` and links the first Navigate lesson
- **AND** the step does not explain `gd` again

### Requirement: Book pages link pages of the graph

In the LazyVim Logseq book, a page of the docs graph SHALL be written as a Logseq link, `[[Page]]`, so that it can be followed with `gd` in Neovim and clicked on the published site. A page name SHALL appear in code formatting only inside a code block, or in text the reader is meant to type character by character. A file path such as `pages/lsg.md` SHALL appear only where the lesson is about the file on disk.

#### Scenario: A page name in backticks

- **WHEN** a book page contains `` `lsg/How-To/Install-with-mise` `` outside a code block and outside a typed example
- **THEN** `mise run docs:check` fails and names the page and the line

#### Scenario: A link the reader types

- **WHEN** a step tells the reader to type `[[lsg/How-To/Install-with-mise]]`
- **THEN** the typed text appears in code formatting as an example to type
- **AND** `mise run docs:check` passes

### Requirement: Book claims about editor behavior cite a source

A statement in the LazyVim Logseq book about how Vim, Neovim, LazyVim or one of LazyVim's plugins behaves, or where a key comes from, SHALL link documentation that supports it: Vim's or Neovim's help, LazyVim's keymap list, or the plugin's own documentation. A statement about logseq-gardener's behavior SHALL link the docs page for that behavior when one exists.

#### Scenario: The origin of K

- **WHEN** a lesson says that `K` is Vim's key for looking up the word under the cursor and that Neovim uses it for a language server's hover
- **THEN** the sentence links Vim's `:help K` and Neovim's documentation of the `K` mapping for language servers

### Requirement: Book lessons continue from one another

Each lesson after the first SHALL open with "Where you are", and its state SHALL be the state the previous lesson ends in: the same program, folder, page and mode. Each Navigate lesson SHALL end with a step that opens the next lesson by following the link to it. A step that names something on the screen SHALL quote the exact text the cursor goes on. A step that sends the reader to another page SHALL say how to return, and the next step SHALL start where the reader returns to.

#### Scenario: Moving from one Navigate lesson to the next

- **WHEN** a reader finishes the last step of a Navigate lesson
- **THEN** the cursor is on the link to the next lesson, and `gd` opens it
- **AND** the next lesson's "Where you are" describes that page, in Normal mode

#### Scenario: A detour to another page

- **WHEN** a step asks the reader to follow a `see-also::` link to another page
- **THEN** the same step says that `Ctrl-o` returns to the lesson
- **AND** the next step starts on the lesson page, on the quoted text the reader left from

### Requirement: Book text matches what the reader sees

When a lesson describes what the screen shows, the description SHALL match what `mise run nvim:first-session` observes for that step. When a known bug can make the screen differ, the step SHALL say what the reader may see instead, what to do, and link the issue.

#### Scenario: A known completion bug

- **WHEN** a Write lesson has the reader type `[[` and part of a page name, and [#1194](https://github.com/codekiln/logseq-gardener/issues/1194) is open
- **THEN** the step says the menu may list words from the page instead of page names, says to type the rest of the name and close it with `]]`, and links #1194

### Requirement: Book drawings fit a half-width window

A reader reads a lesson in a LazyVim window half as wide as the screen, about 86 columns of text on a laptop. In a tutorial page whose title starts with `lsg/Tutorial/Neovim/`, each line of a drawing in a code block SHALL be at most 80 columns wide, counting the outline indent in front of it with a tab as LazyVim's `tabstop` of 2. A line is part of a drawing when, after the indent guides LazyVim shows for nested blocks, it holds a box-drawing character, an arrow or a geometric shape, or lines up words in columns with three or more spaces. `mise run docs:check` SHALL fail, naming the page, the line and its width, when a line of a drawing is wider. A long line of plain text, such as a command or a block's text, wraps without losing its meaning and is not checked.

#### Scenario: A picker drawing wider than the window

- **WHEN** lesson 04 has a code block with a drawing of the Keymaps picker and its preview side by side, 94 columns wide
- **THEN** `mise run docs:check` fails and names the page, each line of the drawing and its width

#### Scenario: A long command

- **WHEN** a lesson's code block holds a `:vsplit` command with a long path and no drawing
- **THEN** `mise run docs:check` passes, because the command wraps without losing its meaning

### Requirement: Book feedback stays answered

The book plan page SHALL keep a ledger of every comment codekiln has made on the book, each with its link and the lesson or rule that answers it. `experiments/neovim-tutorial/book-style.md` SHALL list the phrases codekiln rejected, each with its rewrite rule, and `mise run docs:check` SHALL fail a book page that contains one. A pull request that changes the book SHALL record that its author checked the new text against each ledger entry before it merges.

#### Scenario: A rejected phrase comes back

- **WHEN** a lesson contains "The indent is a tab, as Logseq writes it", which codekiln rejected in [#1191](https://github.com/codekiln/logseq-gardener/issues/1191)
- **THEN** `mise run docs:check` fails and names the page, the line and the rewrite rule

#### Scenario: A new comment from codekiln

- **WHEN** codekiln comments on a book page
- **THEN** the comment is added to the ledger with its link before the pull request that answers it is opened
