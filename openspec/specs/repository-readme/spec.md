## Purpose

Help a new visitor understand, build, and try Logseq Gardener.

## Requirements

### Requirement: Reader entry point

The README SHALL explain, in words that assume no knowledge of Logseq, what Logseq Gardener works on and what it does, then say who it is for, who it is not for, how to install it, and what a reader can do with it, before documentation, contribution and license links. Each use SHALL link its page on the documentation site at <https://codekiln.github.io/logseq-gardener/>. Installation SHALL start with the mise command that installs a released `lsg` globally, `mise use -g github:codekiln/logseq-gardener`, and SHALL show the Neovim plugin's lazy.nvim spec. The README SHALL link the site's install pages for pinning a project, checksums, other platforms and building from source. The README SHALL put commands that install software, change the reader's configuration or need the reader's own garden in `bash` code blocks. `mise run docs:check` SHALL run every `sh` code block in the README with the checkout's release build of `lsg` first on `PATH`, and SHALL fail before it runs any block when an `sh` code block runs `mise use`, `mise install`, `mise trust`, `cargo install` or `brew install`. The README SHALL leave out claims about the project's maturity, its maintainer, the platforms releases build for and its CI runs.

#### Scenario: Reader new to Logseq

- **WHEN** a reader who has never used Logseq reads the README's opening paragraphs
- **THEN** the opening paragraphs explain the note format `lsg` reads and what `lsg` does with it, and explain each Logseq term, such as graph, where it first appears

#### Scenario: Audience

- **WHEN** a reader reaches the sections after the opening
- **THEN** the README says who the project is for and who it is not for before installation

#### Scenario: First use

- **WHEN** `mise run docs:check` runs every `sh` code block in the README
- **THEN** each command runs the `lsg` built from the checkout, succeeds and shows the documented result

#### Scenario: Install with mise

- **WHEN** a reader reaches the README's installation section
- **THEN** it shows the global mise command before any other install method, shows the Neovim plugin's lazy.nvim spec, and links the `lsg/How To/Install with mise` page on the site

#### Scenario: Commands that change the machine

- **WHEN** an `sh` code block in the README runs `mise use -g github:codekiln/logseq-gardener`
- **THEN** `mise run docs:check` fails, prints the block and runs no README command

### Requirement: Verified documentation

README commands and links SHALL be checked. Every README link to the documentation site SHALL return a page. `mise run docs:check` SHALL fail when a README link to the documentation site names a page title that no page in `logseq-gardener-docs/pages/` has. `mise run docs:links` SHALL request every web link in the README and report each one that fails.

#### Scenario: Review README

- **WHEN** the contributor runs documentation checks and README style and purpose assessments
- **THEN** all local links resolve, commands pass, and no unsupported installation or performance claim remains

#### Scenario: Site links

- **WHEN** a contributor runs `mise run docs:links`
- **THEN** every README link to <https://codekiln.github.io/logseq-gardener/> returns a page

#### Scenario: Site link to a missing page

- **WHEN** the README links `https://codekiln.github.io/logseq-gardener/lsg/How%20To/Missing%20Page/` and no page in `logseq-gardener-docs/pages/` is titled `lsg/How To/Missing Page`
- **THEN** `mise run docs:check` fails and names the link
