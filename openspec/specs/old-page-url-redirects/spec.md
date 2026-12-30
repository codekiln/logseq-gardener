## Purpose

`lsg publish --redirect-old-urls` keeps links to a garden's earlier page addresses working after the garden moves to readable URLs. It redirects the `p-<digest>.html` files of earlier lsg builds and the `#/page/<name>` links of Logseq's own published site to the pages the build publishes. It also redirects the old page names a garden lists in `:lsg/redirects`, and the `alias::` names of published pages, so a page keeps its old address after it is renamed.

## Requirements

### Requirement: Redirect option

The publisher SHALL write redirects only when the caller selects them with `SiteOptions::old_url_redirects` or `--redirect-old-urls`. Without the option, the publisher SHALL produce the same files with the same contents as before this capability existed.

#### Scenario: Default output unchanged

- **WHEN** a garden is published without the option by this release and by the previous release, with the same options and `SOURCE_DATE_EPOCH`
- **THEN** the two outputs contain the same files with identical contents

### Requirement: Digest file redirects

With readable URLs and the option, the publisher SHALL write, for each published page, journal and generated namespace page whose route is not `p-<digest of its title>.html`, a file at that name in the output root. Opening the file SHALL take the reader to the page's route and keep the URL's fragment. Without readable URLs, the publisher SHALL write no digest file redirects.

#### Scenario: Old digest link opens the readable page

- **WHEN** a garden with the page `GitP/A/Session` is published with readable URLs and the option, and a reader opens `p-<digest of "GitP/A/Session">.html#ls-block-1`
- **THEN** the browser opens `GitP/A/Session/#ls-block-1`

#### Scenario: Title that keeps its digest file

- **WHEN** a page whose title cannot form a safe path is published with readable URLs and the option
- **THEN** its `p-<digest>.html` file is the page itself, not a redirect

#### Scenario: Digest layout

- **WHEN** a garden is published with the option and without readable URLs
- **THEN** the output has no redirect files, since every page is at its digest file

### Requirement: Redirects from an earlier title spelling

With readable URLs and the option, a page that the publisher titles in another spelling than its file name or `title::` property gives, because the page refers to itself in that spelling as Logseq reads it, SHALL also get a digest file redirect at `p-<digest of the title its file name or title:: gives>.html`. Earlier releases named the page's file after that title.

#### Scenario: Page titled by its own alias

- **WHEN** `pages/Solvespace.md` with `alias:: [[SolveSpace]]` is published with readable URLs and the option
- **THEN** both `p-<digest of "SolveSpace">.html` and `p-<digest of "Solvespace">.html` open `SolveSpace/`

### Requirement: Redirect file contents

Each digest file redirect SHALL redirect with JavaScript turned off, link to the page by its title, name the page's route as its canonical URL and ask search engines not to index it.

#### Scenario: JavaScript off

- **WHEN** a reader with JavaScript turned off opens a digest file redirect
- **THEN** the browser opens the page's route, without its fragment

#### Scenario: Search engines

- **WHEN** a crawler reads a digest file redirect
- **THEN** the file carries `noindex` and a canonical link to the page's route

### Requirement: Logseq hash link redirects

With the option, opening `index.html` with the fragment `#/page/<name>` SHALL take the reader to the published page that `<name>` names by title, journal title or an alias of one published page. The name SHALL be percent-decoded, cut at its first `?`, and compared as page names are compared, ignoring letter case and surrounding slashes. An unknown name SHALL leave the reader on `index.html`. A fragment change on the open `index.html` SHALL be handled the same way.

#### Scenario: Page by title

- **WHEN** a reader opens `index.html#/page/gitp%2Fa%2Fsession` on a site that publishes `GitP/A/Session`
- **THEN** the browser opens that page's route

#### Scenario: Page by alias

- **WHEN** a reader opens `index.html#/page/<alias>` for an alias of one published page
- **THEN** the browser opens that page's route

#### Scenario: Unknown name

- **WHEN** a reader opens `index.html#/page/missing`
- **THEN** the browser stays on `index.html`

#### Scenario: Fragment changes on the open page

- **WHEN** a reader on `index.html` follows a link to `#/page/gitp%2Fa%2Fsession`
- **THEN** the browser opens that page's route

### Requirement: Logseq list link redirects

With the option, opening `index.html` with the fragment `#/all-pages` SHALL open All pages, and with `#/graph` SHALL open the graph view.

#### Scenario: Lists

- **WHEN** a reader opens `index.html#/all-pages` or `index.html#/graph`
- **THEN** the browser opens All pages or `graph.html`

### Requirement: Redirect files checked before output

The publisher SHALL fail before it creates the output directory when a digest file redirect would share its name with another generated file, or when two pages would share one digest file redirect, and the error SHALL name the page and the file.

#### Scenario: Name already generated

- **WHEN** a redirect's `p-<digest>.html` name is already the route of a page that keeps its digest file
- **THEN** publication fails, names the page and the file, and no output directory exists

### Requirement: Redirects from listed old page names

A garden's `logseq/config.edn` MAY set `:lsg/redirects` to a map from an old page name to a current page title, both strings. When `lsg publish` runs with readable URLs and `--redirect-old-urls`, the publisher SHALL write a redirect at the readable URL of each old name. Each redirect SHALL open the current page with the URL's fragment kept, and SHALL have the same contents as the redirect for a `p-<digest>.html` file. The `#/page/<name>` script SHALL also accept each old name. Logseq ignores the key. Without `--redirect-old-urls`, the key SHALL change no output.

#### Scenario: A renamed page

- **WHEN** `:lsg/redirects {"lsg/How To/Install with mise" "lsg/How-To/Install-with-mise"}` is set and the garden is published with readable URLs and the option
- **THEN** opening `lsg/How%20To/Install%20with%20mise/#ls-block-1` takes the browser to `lsg/How-To/Install-with-mise/#ls-block-1`

#### Scenario: Without readable URLs

- **WHEN** the key is set and the garden is published with the option and without readable URLs
- **THEN** the output has no redirect for the listed names

### Requirement: Redirect list checked before output

The publisher SHALL fail before it creates the output directory, with an error naming `logseq/config.edn`, the key and the entry, when `:lsg/redirects` is not a map of strings to strings, when an entry's target is not a title the build publishes, when an old name's route is the route of a published page, or when two old names share one route.

#### Scenario: A target that is not published

- **WHEN** `:lsg/redirects {"Old" "Missing"}` is set and no published page is titled `Missing`
- **THEN** publication fails, the error names the entry, and no output directory exists

#### Scenario: An old name that is still a page

- **WHEN** `:lsg/redirects {"Pear-tart" "Plum-cake"}` is set and `Pear-tart` is a published page
- **THEN** publication fails and the error names the entry

#### Scenario: A chained entry

- **WHEN** `:lsg/redirects {"Pear tart" "Pear-tart" "Pear-tart" "Pear-Tart"}` is set and only `Pear-Tart` is published
- **THEN** publication fails and the error names the entry `"Pear tart" "Pear-tart"`, whose target is not published

### Requirement: Redirects from alias URLs

With readable URLs and `--redirect-old-urls`, the publisher SHALL write a redirect at the readable URL of each `alias::` name of a published page or journal, when that alias names one published page. The redirect SHALL open that page with the URL's fragment kept, and SHALL have the same contents as the redirect for a `p-<digest>.html` file. This matches Logseq 0.10.15, which opens an alias's source page when a link names the alias (`get-alias-source-page` in [`frontend/db/model.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs)).

The URL SHALL come from the alias as the author spelled it, with each folder that a published route also has, compared ignoring letter case, in that route's spelling. The publisher SHALL write no redirect, and SHALL report no error, for an alias:

- that names more than one published page, since Logseq picks one by database order;
- whose URL, compared as a case-insensitive file system compares names, is the route of a published page, journal, namespace page or reference-only page, including the page's own title in another letter case;
- whose URL a generated file, a `:lsg/redirects` entry or an earlier alias already holds;
- whose first segment is a file or folder the build writes at the output root, whose last segment is `index.html`, or that cannot have a readable URL.

Aliases of a page that `public:: false` or the all-pages-public rule withholds SHALL get no redirect. Names that only links, tags or property values write are not aliases and get none; nor do the pages Logseq creates for property keys or in every graph. Without readable URLs or without the option, aliases SHALL change no output.

#### Scenario: A renamed page that keeps its old name as an alias

- **WHEN** `lsg/How-To/Edit-a-Logseq-Graph` has `alias:: [[lsg/How To/Edit a Garden]]` and the garden is published with readable URLs and the option
- **THEN** opening `lsg/How%20To/Edit%20a%20Garden/#ls-block-1` takes the browser to `lsg/How-To/Edit-a-Logseq-Graph/#ls-block-1`

#### Scenario: An alias that names two pages

- **WHEN** `Notes/Renamed page` and `Notes/Second` both have `alias:: Shared`
- **THEN** the output has no `Shared/` redirect

#### Scenario: An alias whose URL a page holds

- **WHEN** `Notes/Renamed page` has `alias:: [[Notes/Kept]]` and `Notes/Kept` is a published page
- **THEN** `Notes/Kept/` is the page `Notes/Kept`, not a redirect

#### Scenario: An alias spelled in another letter case

- **WHEN** `Notes/Renamed page` has `alias:: [[notes/Old Name]]` and `Notes/` holds published pages
- **THEN** the redirect is at `Notes/Old%20Name/`

#### Scenario: An alias of a withheld page

- **WHEN** `Notes/Hidden` has `public:: false` and `alias:: [[Notes/Secret]]`
- **THEN** the output has no `Notes/Secret/` redirect

#### Scenario: A journal's alias

- **WHEN** a published journal has `alias:: [[Retro]]` and no page is titled `Retro`
- **THEN** opening `Retro/` takes the browser to the journal's route

#### Scenario: Without readable URLs

- **WHEN** a page has an alias and the garden is published with the option and without readable URLs
- **THEN** the output has no redirect at the alias's name
