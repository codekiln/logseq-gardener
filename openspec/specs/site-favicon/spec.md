# site-favicon Specification

## Purpose

A garden author names the browser-tab icons of the published site with one entry in the garden's `logseq/config.edn`. `lsg publish` checks the files, copies them to the site root and links them from every full page. A garden without the entry publishes the same site as before.

## Requirements

### Requirement: Name icons with `:lsg/favicon`

`lsg publish` SHALL add favicons to a site only when the garden's `logseq/config.edn` holds a top-level `:lsg/favicon` key whose value is a map with one or more of the entries `:svg`, `:png`, `:ico` and `:apple-touch-icon`, each a string path relative to the garden folder. A value that is not a map, an empty map, another entry, a value that is not a string, a repeated entry, a repeated key or a key nested inside another entry SHALL stop the build before it creates the output directory, exit 1 with empty stdout, and write a message to stderr that names `logseq/config.edn`, the key and the problem. `lsg publish` SHALL have no flag for favicons. A garden without the key SHALL publish the same files as without this change.

#### Scenario: All four entries

- **WHEN** a garden whose config holds `:lsg/favicon {:svg "assets/favicon.svg" :png "assets/favicon-32.png" :ico "assets/favicon.ico" :apple-touch-icon "assets/apple-touch-icon.png"}` is published
- **THEN** the output holds `lsg-favicon.svg`, `lsg-favicon.png`, `favicon.ico` and `lsg-apple-touch-icon.png` at its root, each identical to its source file

#### Scenario: Unknown entry

- **WHEN** the key holds `{:icon "assets/favicon.png"}`
- **THEN** the build exits 1 with empty stdout, names `logseq/config.edn` and `:lsg/favicon`, lists the accepted entries, and creates no output directory

#### Scenario: No key

- **WHEN** a garden without the key is published
- **THEN** no page carries a `rel="icon"` link and the output holds none of the favicon files

### Requirement: Check each icon file before output

Each path SHALL be relative, hold no `..` segment or backslash, and resolve to a regular file inside the garden folder after symlinks. Each file SHALL be at most 100 KB. An `:ico` file SHALL start with an ICO header holding at least one image. A `:png` file SHALL be a PNG with a square image. An `:apple-touch-icon` file SHALL be a PNG with a square image of 120 to 1,024 pixels on a side. An `:svg` file SHALL be UTF-8 text whose first element is `<svg`, after an optional byte order mark, XML declaration, comments and doctype. A file that fails SHALL stop the build before output with a message that names the entry, the path and the check that failed.

#### Scenario: Wrong format

- **WHEN** `:svg` names a PNG file
- **THEN** the build stops and the message names `:svg`, the path and says the file is not an SVG image

#### Scenario: Path outside the garden

- **WHEN** `:ico` names `../favicon.ico`
- **THEN** the build stops and the message says the path must be inside the garden folder

### Requirement: Link the icons from every full page

Every full page, including the home page, journals feed, All pages, graph view, namespace pages and page folders, SHALL carry in its head one link per named entry, in this order: `<link rel="icon" href="favicon.ico">`, `<link rel="icon" type="image/png" sizes="NxN" href="lsg-favicon.png">` with the PNG's side, `<link rel="icon" type="image/svg+xml" href="lsg-favicon.svg">` and `<link rel="apple-touch-icon" href="lsg-apple-touch-icon.png">`. Each URL SHALL be relative to the output root and SHALL resolve through the page's `<base>` under readable URLs. Redirect pages, reference fragments and query fragments SHALL NOT carry the links. With `--readable-urls`, a page whose title's first segment is one of the four file names SHALL stop the build before output, as for other generated files. The files SHALL NOT be listed in `lsg-site.json`.

#### Scenario: Nested readable page under a path

- **WHEN** a site with the key is published with `--readable-urls` and a reader opens `Docs/Guide/Start/` under `/garden/`
- **THEN** the browser requests `/garden/lsg-favicon.svg` and it returns 200

#### Scenario: Fragments and redirects

- **WHEN** the site holds an old-address redirect page and a references fragment
- **THEN** neither contains a `rel="icon"` link

### Requirement: Publishing help and documentation

`lsg publish help` SHALL describe the key, its entries, the checks, the output names and the link order, and SHALL name the reference page `lsg/Ref/Favicon Options`. The documentation graph SHALL hold that page.

#### Scenario: Help section

- **WHEN** a reader runs `lsg publish help section favicons`
- **THEN** the output shows an example key and names `lsg/Ref/Favicon Options` with its link

