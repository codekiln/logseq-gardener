## MODIFIED Requirements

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
