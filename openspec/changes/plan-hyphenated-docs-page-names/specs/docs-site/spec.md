## MODIFIED Requirements

### Requirement: Build the site with lsg from the same commit

`mise run docs:site` SHALL build `lsg` from the checkout and publish the docs graph with that binary into a directory that does not exist yet, using `--graph logseq-gardener-docs`, `--filename-format triple-lowbar`, `--include lsg`, `--include Diataxis`, `--homepage lsg`, `--search`, the readable page URL option and `--redirect-old-urls` of `lsg publish`. It SHALL accept `--output DIR`; without it, it SHALL publish into a new directory under `target/docs-site/`.

#### Scenario: Fresh build

- **WHEN** a contributor runs `mise run docs:site` twice
- **THEN** each run builds `lsg` from the checkout and writes a new directory whose `index.html` shows the `lsg` page and which contains `lsg-site.json` and the search manifest

#### Scenario: Readable page URLs

- **WHEN** `mise run docs:site` publishes the page `lsg/How-To/Install-with-mise`
- **THEN** the page's URL relative to the site root is `lsg/How-To/Install-with-mise/`, and `lsg-site.json` gives that URL as the page's `url`

## ADDED Requirements

### Requirement: Old docs URLs open the renamed pages

`logseq-gardener-docs/logseq/config.edn` SHALL list in `:lsg/redirects` each title a docs page had before it was hyphenated, each title a docs journal had before the graph set its `yyyy-MM-dd` title format, and any other earlier title that published pages or `lsg` help have linked, mapped to the page's current title. The built site SHALL have a redirect at each listed title's readable URL.

#### Scenario: A URL that an older lsg prints

- **WHEN** a reader opens `https://codekiln.github.io/logseq-gardener/lsg/Ref/Static%20Search%20Data/`, which the help of earlier releases prints
- **THEN** the browser opens `lsg/Ref/Static-Search-Data/`

#### Scenario: An earlier title that was not only respelled

- **WHEN** a reader opens `lsg/How%20To/Edit%20a%20Garden%20in%20Neovim/`
- **THEN** the browser opens `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim/`

#### Scenario: A journal URL from before the title format

- **WHEN** a reader opens `Dec%2018th%2C%202026/`
- **THEN** the browser opens `2026-12-18/`
