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

The landing page `lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers` SHALL open, before any lesson list or reading instructions, with what logseq-gardener is and who the book is for, then sections that say why Logseq is special, why the reader should care and why Neovim makes it possible. The sections SHALL use codekiln's examples from [#1201](https://github.com/codekiln/logseq-gardener/issues/1201): the pages `[[Foods/Fruits/Apple]]` and `[[Foods/Fruits/Banana]]` and their files next to each other in `pages/`, blocks nested under blocks, and Markdown that reads well as text. The sort-order listing SHALL use only pages in codekiln's `Foods/Fruits` namespace. The nested-block example SHALL quote a real term page of the docs graph as text and link that page, so a reader can open it with `gd`. "Why Neovim" SHALL link the term page `lsg/Language-Server` without naming the program `lsg lsp`, and that page SHALL say how the plugin, Lua code in Neovim, differs from the language server, a separate program that reads the graph and answers Neovim's requests. Each of block, namespace, graph and Logseq's Markdown SHALL link its term page the first time the landing page names it.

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
