## ADDED Requirements

### Requirement: Report page names that are not URL-safe

When the garden's `logseq/config.edn` sets `:lsg/url-safe-page-names true`, the publisher SHALL report one diagnostic for each page it gives a route whose title is not URL-safe, as the `language-server` capability defines it. The diagnostic SHALL name the page, what makes the name unsafe and the name `url_safe_name` suggests, or say that no name is suggested. Without the key, or with `false`, the publisher SHALL report no such diagnostic. The check SHALL change no route and no output file.

Logseq 0.10.15 has no URL-safe check, so this requirement matches no Logseq behaviour. It covers each page that the build gives a URL, because the URL is what the check protects.

#### Scenario: A page with a file

- **WHEN** the key is `true` and the build publishes `pages/Pear tart.md`
- **THEN** the report contains one diagnostic naming `Pear tart`, `a space` and the suggestion `Pear-tart`

#### Scenario: A page that a link, a tag or a property value names, with no file

- **WHEN** the key is `true` and a published page links `[[Pear tart]]`, tags `#[[Plum cake]]` and writes `related:: [[Fig roll]]`, and no file has those titles
- **THEN** the report contains a diagnostic for each of `Pear tart`, `Plum cake` and `Fig roll` that the build publishes as a reference-only page

#### Scenario: A namespace parent with no file

- **WHEN** the key is `true` and the build publishes `pages/Fruit Notes___Apple.md`, so it generates the namespace page `Fruit Notes`
- **THEN** the report contains a diagnostic for `Fruit Notes` and one for `Fruit Notes/Apple`

#### Scenario: An alias

- **WHEN** the key is `true` and the page `Pear-tart` writes `alias:: [[Pear tart]]`
- **THEN** the report contains no diagnostic for the alias, which gets no route

#### Scenario: Journals

- **WHEN** the key is `true` and the build publishes the journal `journals/2026_12_05.md`, titled `Dec 5th, 2026`, and a page links the journal of a day that has no file
- **THEN** the report contains no URL-safe diagnostic for either journal, because the journal title format names them

#### Scenario: A name written in another letter case

- **WHEN** the key is `true`, `pages/Pear-tart.md` exists, and another page links `[[pear-tart]]`
- **THEN** the report contains no diagnostic, because the link names the same page and its title is safe

#### Scenario: A hidden page

- **WHEN** the key is `true` and `pages/Pear tart.md` writes `public:: false`, or `:hidden` lists its folder
- **THEN** the report contains no URL-safe diagnostic for it, because the build gives it no route

#### Scenario: Pages Logseq creates

- **WHEN** the key is `true` and the build publishes the pages Logseq creates in every graph, such as `TODO`, `Contents` and `card`, and the page Logseq makes for the property key `rating::`
- **THEN** the report contains no URL-safe diagnostic for them, since their names are safe

#### Scenario: A garden without the key

- **WHEN** `logseq/config.edn` has no `:lsg/url-safe-page-names` and the build publishes `pages/Pear tart.md`
- **THEN** the report contains no URL-safe diagnostic
