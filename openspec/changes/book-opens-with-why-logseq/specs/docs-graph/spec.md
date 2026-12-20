## ADDED Requirements

### Requirement: Home page leads with the LazyVim Logseq book

The docs graph's home page, `lsg`, SHALL say in its first block that `lsg` helps a reader keep a knowledge garden in the format of Logseq before 1.0, as a Neovim plugin for LazyVim and as a command-line tool. Its first section SHALL link `lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers` and say who the book is for. The page SHALL keep its `Get started` section with the embedded install block, because `lsg/Tutorial/Neovim/Follow Links Between Pages` sends the reader there.

#### Scenario: Reader opens the docs site

- **WHEN** `mise run docs:site` publishes the docs graph and a reader opens the site's home page
- **THEN** the first section after the opening paragraph links the LazyVim Logseq book, before any section about the command line

#### Scenario: Follow Links Between Pages still finds its targets

- **WHEN** a reader follows "Follow Links Between Pages" from `lsg.md`
- **THEN** the page has a `Get started` heading with the link `[[lsg/How To/Install with mise]]` and the embed of its install block

### Requirement: The book opens with why Logseq and Neovim

The landing page `lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers` SHALL open, before any lesson list or reading instructions, with what logseq-gardener is and who the book is for, then sections that say why Logseq is special, why the reader should care and why Neovim makes it possible. The sections SHALL use codekiln's examples from [Issue #1201 · Open the docs site with the LazyVim Logseq book, and open the book with why Logseq and Neovim](https://github.com/codekiln/logseq-gardener/issues/1201): the pages `[[Foods/Fruits/Apple]]` and `[[Foods/Fruits/Banana]]` and their files next to each other in `pages/`, blocks nested under blocks, and Markdown that reads well as text. Each mention of a page in the `Foods/Fruits` namespace SHALL be a `[[link]]` to a real page of the docs graph, the sort-order listing SHALL show those pages' files as text, and the nested-block example SHALL quote `Foods/Fruits/Apple` as text, so one example covers both hierarchies and a reader can open each page with `gd`. "Why Neovim" SHALL link the term page `lsg/Language-Server` without naming the program `lsg lsp`, and that page SHALL say how the plugin, Lua code in Neovim, differs from the language server, a separate program that reads the graph and answers Neovim's requests. Each of block, namespace, graph and Logseq's Markdown SHALL link its term page the first time the landing page names it.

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

### Requirement: Example pages of the LazyVim Logseq book

The docs graph SHALL contain the pages `Foods/Fruits`, `Foods/Fruits/Apple`, `Foods/Fruits/Banana` and `Foods/Fruits/Cherry`, the example namespace the book's landing page links. Each example page SHALL carry `tags:: [[lsg/Example]]`, and its first block SHALL say it is an example for the book and link `[[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]]`. `mise run docs:check` SHALL fail, naming the page, when a page tagged `[[lsg/Example]]` lacks that link in its first block. The page `lsg/Example` SHALL explain what an example page is, and its Pages tagged with section lists every example, in Logseq and on the site. `Foods/Fruits/Apple` SHALL have short blocks nested at least two levels deep.

The example pages are ordinary pages with files, so `lsg` treats them as Logseq 0.10.15 does any page with a file: `[[` completion offers them, and `mise run parity:pages` compares them with Logseq like every other page. `Foods`, their namespace parent, has no file and is a page as any namespace parent is. The other page cases of the Logseq parity rule are unchanged by these pages and do not apply.

#### Scenario: Example page without the book link

- **WHEN** `mise run docs:check` runs on a graph where `Foods/Fruits/Cherry` carries `tags:: [[lsg/Example]]` and its first block is `- Cherry`
- **THEN** the check fails and names `Foods___Fruits___Cherry.md`

#### Scenario: Completion offers the example pages

- **WHEN** a reader in the docs graph types `[[Foods/Fr` in Neovim with `lsg`'s plugin
- **THEN** the completion menu lists `Foods/Fruits`, `Foods/Fruits/Apple`, `Foods/Fruits/Banana` and `Foods/Fruits/Cherry`

## MODIFIED Requirements

### Requirement: Page titles and tags by reader need

Every page in `logseq-gardener-docs/pages/` other than `contents.md`, the kind index pages and the book's example pages, which carry `tags:: [[lsg/Example]]`, SHALL have a title in the `lsg` namespace that names its Diataxis kind: `lsg/How To/<task>` for a how-to page, `lsg/Tutorial/<goal>` for a tutorial, `lsg/Ref/<subject>` for a reference page, and `lsg` or `lsg/<concept>` for an explanation page. Each such page SHALL carry a `tags::` page property holding the tag of its kind: `[[Diataxis/How To]]`, `[[Diataxis/Tutorial]]`, `[[Diataxis/Reference]]` or `[[Diataxis/Explanation]]`. `mise run docs:check` SHALL fail when a page's kind tag is missing or does not match its title.

#### Scenario: Tag matches the title

- **WHEN** `mise run docs:check` runs on a graph where `lsg/Ref/Command Line` carries `tags:: [[Diataxis/How To]]`
- **THEN** the check fails and names `lsg/Ref/Command Line` and the expected tag `[[Diataxis/Reference]]`

#### Scenario: Explanation named after its concept

- **WHEN** a page explains the parser decision
- **THEN** its title is `lsg/Parser Adoption` and it carries `tags:: [[Diataxis/Explanation]]`

#### Scenario: Example page of the book

- **WHEN** `mise run docs:check` runs on a graph where `Foods/Fruits/Apple` carries `tags:: [[lsg/Example]]` and no kind tag
- **THEN** the kind-tag check passes that page

#### Scenario: Page outside lsg without the example tag

- **WHEN** `mise run docs:check` runs on a graph where `Foods/Fruits/Cherry` carries no `tags::` property
- **THEN** the check fails, names the page, and says it needs a title that names its kind or the tag `[[lsg/Example]]`
