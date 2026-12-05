# Spec Delta

## MODIFIED Requirements

### Requirement: Head tags on every full page

Every full page of an installable site, including the home page, journals feed, All pages, graph view, namespace pages and page folders, SHALL carry in its head a link with `rel="manifest"` to `lsg.webmanifest`, a link with `rel="apple-touch-icon"` to `lsg-icon.png`, and two `theme-color` meta elements, one for `(prefers-color-scheme: light)` and one for `(prefers-color-scheme: dark)`, whose colours are the header colours of the light and dark themes. Each URL SHALL be relative to the output root and SHALL resolve through the page's `<base>` under readable URLs. Redirect pages, reference fragments and query fragments SHALL NOT carry the tags. The head SHALL gain no other element for installation, and no `apple-mobile-web-app-*` element. When the garden's `:lsg/favicon` key names an `:apple-touch-icon`, the page SHALL leave out the installation `apple-touch-icon` link and carry only the favicon key's link to `lsg-apple-touch-icon.png`; the manifest SHALL still list `lsg-icon.png`.

#### Scenario: Nested readable page

- **WHEN** an installable site is published with `--readable-urls` and a reader opens `GitP/A/Session/` under `/gitpa/`
- **THEN** the browser requests `/gitpa/lsg.webmanifest` and `/gitpa/lsg-icon.png` and both return 200

#### Scenario: Fragments and redirects

- **WHEN** the site holds an old-address redirect page and a references fragment
- **THEN** neither contains a manifest link

#### Scenario: Plugin host navigation

- **WHEN** a site with a plugin turned on is installable and a reader follows a link without a full page load
- **THEN** the document still holds the manifest link and the browser keeps the installed identity

#### Scenario: Favicon key names a touch icon

- **WHEN** a garden sets `:lsg/install` and `:lsg/favicon {:apple-touch-icon "assets/apple-touch-icon.png"}`
- **THEN** each full page carries one `apple-touch-icon` link, to `lsg-apple-touch-icon.png`, and `lsg.webmanifest` still lists `lsg-icon.png`
