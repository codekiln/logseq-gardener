## Why

codekiln wants a page's name, its file name and its published URL to be the same text, so a person who knows one can type the others, even on a phone. The docs site breaks this for almost every page: `lsg/How To/Install with mise` is published at `lsg/How%20To/Install%20with%20mise/`. codekiln asked for the docs garden to use hyphenated names by Sunday 2026-12-20. The rename itself is mechanical, and `lsg lsp` can already do it one page at a time. The work that needs a plan is everything around it: old URLs that released `lsg` binaries and codekiln's gardens already link, a check so new pages stay hyphenated, and a way to rename many pages without an editor. The design's Context lists the options weighed and the evidence.

## What Changes

- Every page in `logseq-gardener-docs/pages/` whose name has a space gets the same name with hyphens, keeping its letter case: `lsg/How To/Look Up a Page File` becomes `lsg/How-To/Look-Up-a-Page-File`. `rename-map.tsv` in this change lists every page and its new name.
- `lsg rename OLD NEW` renames a page on disk with the rename `lsg lsp` already does, with `--dry-run` to list the changes first.
- `lsg publish` reports a diagnostic for each published page whose name is not URL-safe when the garden sets `:lsg/url-safe-page-names true`. The docs site build already fails on any diagnostic, so a new page with a space fails CI.
- A garden's `logseq/config.edn` can map old page names to current ones with `:lsg/redirects`, and `lsg publish --redirect-old-urls` writes a redirect page at each old name's URL.
- The docs site turns on `:lsg/url-safe-page-names`, lists every old name in `:lsg/redirects` and publishes with `--redirect-old-urls`.
- The docs garden titles journals with `yyyy-MM-dd`, so the journal of 2026-12-18 is published at `2026-12-18/` in place of `Dec%2018th%2C%202026/`.
- Links to docs pages from the repository follow the rename: help text and its tests, `README.md`, `CONTRIBUTING.md`, the RuleSync sources, scripts, mise tasks, code comments and current specs. Archived OpenSpec changes keep the names they were written with.
- The URL-safe check in `lsg lsp` and `lsg publish` flags every character the site's URL would percent-encode, such as `,`, `'` and `(`. Today it flags only white space and the characters Logseq escapes in a file name.

## Capabilities

### New Capabilities

- `page-rename-command`: `lsg rename` renames a page in a garden on disk, as Logseq and `lsg lsp` rename one.

### Modified Capabilities

- `docs-graph`: page titles use hyphens in place of spaces, journals use `yyyy-MM-dd` titles, and the graph turns on the URL-safe page name check.
- `docs-site`: readable URLs have no `%20`, and the build writes redirects from every old page URL.
- `local-static-publishing`: the publisher reports page names that are not URL-safe in a garden that asks for URL-safe names.
- `old-page-url-redirects`: redirects from old page names that `logseq/config.edn` lists.
- `language-server`: `lsg lsp` also warns about a page name with a character the site's URL percent-encodes, such as `,`, and its quick fix drops that character.

## Impact

- Rust: a new `rename` command in `src/`, the SDK's publisher and `old_urls.rs`, `url_safe_names.rs`, help text in `src/help.rs` and `src/docs.rs`, and tests in `tests/publish.rs` and `tests/docs_links.rs`.
- Docs garden: every page file with a space in its name, `logseq/config.edn`, and every link between pages.
- Repository text that names docs pages or their URLs, listed in the design's section Places that link docs pages by name or URL.
- Outside this repository: some pages in codekiln's encode garden link the docs site by URL. The redirects keep those links working, and a worker updates them under [Issue #1210 · Point the encode garden's links at the hyphenated docs URLs](https://github.com/codekiln/logseq-gardener/issues/1210) once the docs rename deploys.

## Citations

- [My/Principle/Referential-Transparency](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Referential-Transparency.md)
- [My/AI/Rule/Logseq/New-Page-Names-Follow-Referential-Transparency](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Logseq___New-Page-Names-Follow-Referential-Transparency.md)
- [My/Pref/Logseq/Namespaces/Should-be/Slugified](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Logseq___Namespaces___Should-be___Slugified.md)
- [Logseq/Pref/Page/Name](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Pref___Page___Name.md)
- [My/AI/Rule/Logseq/No Aliases Unless Asked](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Logseq___No%20Aliases%20Unless%20Asked.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/AI/Rule/Escalate-Only-Decisions-at-My-Level](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Escalate-Only-Decisions-at-My-Level.md)
