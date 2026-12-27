## ADDED Requirements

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

## MODIFIED Requirements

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

### Requirement: Home page leads with the LazyVim Logseq book

The docs graph's home page, `lsg`, SHALL say in its first block that `lsg` helps a reader keep a knowledge garden in the format of Logseq before 1.0, as a Neovim plugin for LazyVim and as a command-line tool. Its first section SHALL link `lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers` and say who the book is for. The page SHALL keep its `Get started` section with the embedded install block, so a reader who arrives at the site's home page can install `lsg` from there.

#### Scenario: Reader opens the docs site

- **WHEN** `mise run docs:site` publishes the docs graph and a reader opens the site's home page
- **THEN** the first section after the opening paragraph links the LazyVim Logseq book, before any section about the command line

#### Scenario: Home page shows how to install

- **WHEN** a reader opens `lsg.md`
- **THEN** `lsg.md` has a `Get started` heading with the link `[[lsg/How-To/Install-with-mise]]` and the embed of its install block
