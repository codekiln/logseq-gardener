## ADDED Requirements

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
