## ADDED Requirements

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
