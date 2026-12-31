## Purpose

`mise run docs:site` publishes the docs graph with the `lsg` built from the same commit, and a GitHub Actions workflow deploys the result to https://codekiln.github.io/logseq-gardener/. A build that reports any `lsg` diagnostic fails, so every build of the site also tests the publisher on a real garden. Each release archive carries the docs graph of its commit.

## Requirements

### Requirement: Build the site with lsg from the same commit

`mise run docs:site` SHALL build `lsg` from the checkout and publish the docs graph with that binary into a directory that does not exist yet, using `--graph logseq-gardener-docs`, `--filename-format triple-lowbar`, `--include lsg`, `--include Diataxis`, `--include Foods`, `--include Logseq`, `--include mise`, `--include Obsidian`, `--homepage lsg`, `--search`, the readable page URL option and `--redirect-old-urls` of `lsg publish`. It SHALL accept `--output DIR`; without it, it SHALL publish into a new directory under `.try/docs-site/` in the checkout.

#### Scenario: Fresh build

- **WHEN** a contributor runs `mise run docs:site` twice
- **THEN** each run builds `lsg` from the checkout and writes a new directory whose `index.html` shows the `lsg` page and which holds `lsg-site.json` and the search manifest

#### Scenario: Readable page URLs

- **WHEN** `mise run docs:site` publishes the page `lsg/How-To/Install-with-mise`
- **THEN** the page's URL relative to the site root is `lsg/How-To/Install-with-mise/`, and `lsg-site.json` gives that URL as the page's `url`

#### Scenario: Example pages published

- **WHEN** `mise run docs:site` publishes the docs graph
- **THEN** the site has a page at `Foods/Fruits/Apple/`, the book's links to it work, and the site's navigation shows the `Foods` pages only in its "All pages" list

#### Scenario: A renumbered lesson keeps its old URL

- **WHEN** `logseq-gardener-docs/logseq/config.edn` lists `lsg/Tutorial/Neovim/Follow-Links-Between-Pages` under `:lsg/redirects`, pointing at lesson 02, and `mise run docs:site` publishes the docs graph
- **THEN** the site's `lsg/Tutorial/Neovim/Follow-Links-Between-Pages/` opens lesson 02

### Requirement: Fail on any diagnostic

`mise run docs:site` SHALL fail when publishing reports one or more diagnostics. It SHALL print every diagnostic and keep the output directory for inspection.

#### Scenario: Unsupported syntax

- **WHEN** a page holds syntax that `lsg` reports as unsupported
- **THEN** `mise run docs:site` exits with a non-zero status and prints the diagnostic

### Requirement: Check the docs in CI

`mise run docs:check` SHALL run `mise run docs:site`, run every `sh` code block in `README.md`, and check that each relative link in `README.md`, `CONTRIBUTING.md`, `THIRD_PARTY_NOTICES.md` and every Markdown file under `docs/` or under `logseq-gardener-docs/` outside `logseq-gardener-docs/pages/` names an existing file. `mise run ci` SHALL run `mise run docs:check`. The CI job that runs `mise run ci` SHALL check out the repository's full git history, so the site's page dates come from complete history.

#### Scenario: Pull request with a broken page link

- **WHEN** a pull request adds a page that links a page missing from the graph
- **THEN** the CI job fails at `mise run docs:check`

#### Scenario: Page dates in CI

- **WHEN** CI builds the site
- **THEN** the checkout holds the full history and the build reports no diagnostic about a shallow clone

### Requirement: Deploy to GitHub Pages

A GitHub Actions workflow SHALL build the site with `mise run docs:site` on every pull request, every push to `main` and every manual run. Each run SHALL upload the site as an artifact with `actions/upload-pages-artifact`. On a push to `main`, or a manual run on `main`, a deploy job SHALL publish that artifact with `actions/deploy-pages` to https://codekiln.github.io/logseq-gardener/. The build job SHALL have read access to repository contents only, and only the deploy job SHALL have `pages: write` and `id-token: write`. Deploy jobs SHALL run one at a time and SHALL let a running deployment finish.

#### Scenario: Pull request preview

- **WHEN** the workflow runs for a pull request
- **THEN** the run holds the site as a downloadable artifact and deploys nothing

#### Scenario: Deployment from main

- **WHEN** a pull request merges into `main`
- **THEN** the workflow deploys the site built from the merge commit, and https://codekiln.github.io/logseq-gardener/ shows its `lsg` page

### Requirement: Docs graph in release archives

Each binary archive of a release SHALL contain the docs graph: `logseq-gardener-docs/logseq/config.edn` and every page in `logseq-gardener-docs/pages/`, so a reader can open the graph in Logseq without network access.

#### Scenario: Graph in an archive

- **WHEN** dist builds a release archive
- **THEN** the archive holds `logseq-gardener-docs/logseq/config.edn`, `logseq-gardener-docs/pages/lsg.md` and `docs/dependency-sources.json`

### Requirement: Old docs URLs open the renamed pages

`logseq-gardener-docs/logseq/config.edn` SHALL map each earlier title of a docs page to the page's current title in `:lsg/redirects`. The earlier titles are each page's title from before the hyphenated rename, each journal's title from before `config.edn` set the `yyyy-MM-dd` title format, such as `Dec 18th, 2026`, and any other earlier title that a published page or `lsg` help has linked. The built site SHALL have a redirect at each listed title's readable URL.

#### Scenario: A URL that an older lsg prints

- **WHEN** a reader opens `https://codekiln.github.io/logseq-gardener/lsg/Ref/Static%20Search%20Data/`, which the help of earlier releases prints
- **THEN** the browser opens `lsg/Ref/Static-Search-Data/`

#### Scenario: An old alias that became a redirect

- **WHEN** a reader opens `lsg/How%20To/Edit%20a%20Garden%20in%20Neovim/`
- **THEN** the browser opens `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim/`

#### Scenario: A journal URL from before the title format

- **WHEN** a reader opens `Dec%2018th%2C%202026/`
- **THEN** the browser opens `2026-12-18/`

### Requirement: The published journal includes unfolded entries

Before it builds the site, the Docs site workflow SHALL run `mise run docs:journal-fold`, so each journal page on the site ends with the entries of `logseq-gardener-docs/.journal-entries/` for its day, in merge order, as one top-level block each. A day with entries and no journal file SHALL get a journal page. Entry files are in a hidden folder, so the site SHALL publish no page for an entry file.

This requirement decides which journal pages the site publishes. Logseq 0.10.15 skips hidden folders when it loads a graph, and `lsg` does the same ([lsg/Ref/Garden-Loading](https://github.com/codekiln/logseq-gardener/blob/main/logseq-gardener-docs/pages/lsg___Ref___Garden-Loading.md)), so an entry file is never a page in either. The fold writes ordinary journal files, so every other page case in `.rulesync/rules/logseq-parity.md` loads and publishes as it does today: only the journal with a file and the journal without one are affected, and the scenarios cover both.

#### Scenario: An entry for a day that has a journal

- **WHEN** the site is built on a commit that holds `journals/2026_12_30.md` and the entry file `.journal-entries/2026_12_30/ghi-2133-journal-without-conflicts.md`
- **THEN** the page `2026-12-30` shows the journal's blocks followed by the entry's block

#### Scenario: An entry for a day without a journal

- **WHEN** the site is built on a commit whose only file for 2026-12-31 is `.journal-entries/2026_12_31/ghi-1-first.md`
- **THEN** the site has the page `2026-12-31` with the entry's block, and no page named `ghi-1-first`
