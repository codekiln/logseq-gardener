## Context

### What codekiln asked for

codekiln wants the docs garden to use hyphenated page names by Sunday 2026-12-20, following [My/Principle/Referential-Transparency](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Referential-Transparency.md): a page's name, its file name and its published URL are the same text, apart from `/` becoming `___` in the file name. [Issue #1062 · Rename the docs site's pages to hyphenated names, so each URL matches its page name](https://github.com/codekiln/logseq-gardener/issues/1062) states the acceptance for the docs site, and this change is its plan.

"Kebab case" usually means lower-case words joined by hyphens. codekiln's rule [My/AI/Rule/Logseq/New-Page-Names-Follow-Referential-Transparency](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Logseq___New-Page-Names-Follow-Referential-Transparency.md) and [Logseq/Pref/Page/Name](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Pref___Page___Name.md) say "hyphens in place of spaces, Title Case kept", and the docs pages added this week already follow that, such as `lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers`. This change follows the rule: hyphens in place of spaces, letter case as written. The documents call these hyphenated names.

### What exists already

- `lsg lsp` renames a page with `textDocument/rename`: it renames the file, rewrites every link, tag, embed and property value that names the page, renames namespace children, follows `:default-home`, and merges into a page that already has the new name. The design of [the lsp-rename-page change](https://github.com/codekiln/logseq-gardener/blob/main/openspec/changes/archive/2026-11-15-lsp-rename-page/design.md) traces each step to Logseq's `rename!`.
- With `:lsg/url-safe-page-names true` in `logseq/config.edn`, `lsg lsp` warns on an open page whose name is not URL-safe and offers a quick fix that renames it ([PR #960 · warn about page names that are not URL-safe, and rename them](https://github.com/codekiln/logseq-gardener/pull/960)). Nothing outside an editor reads the key, and the docs garden does not set it.
- `lsg publish --redirect-old-urls` writes redirects from earlier digest file names and from Logseq's `#/page/<name>` links. It has no way to redirect from an earlier page name. [Issue #1154 · Redirect a page's alias URLs to the page in a site with readable URLs](https://github.com/codekiln/logseq-gardener/issues/1154) proposes redirects from aliases. The docs site does not pass the option.
- `mise run docs:site` fails on any diagnostic of `lsg publish`, and CI runs it on every pull request.

### Inventory

[`rename-map.tsv`](rename-map.tsv) lists every file in `logseq-gardener-docs/pages/` with its new title and file name, plus the namespace parents that have no file. Every new name is the old name with each run of white space replaced by one hyphen, which is also what `url_safe_name` suggests for these names. Pages whose names have no space, such as `lsg`, `Diataxis` and `contents`, keep their names. The `note` column marks the names that need a word of explanation; none of them changes the rule.

### Reach

What names a docs page by its title, file name or URL, outside the page itself:

- **Docs garden.** Page links, `tags::` values (every page carries a `Diataxis/...` kind tag), `alias::` values, embeds, and `:favorites` and `:default-home` in `logseq/config.edn`. `lsg rename` rewrites all of these except `:favorites`, which `lsg`'s rename does not update yet.
- **Help text.** `src/help.rs` links pages through `docs::page_link`, and `tests/publish.rs`, `tests/docs_links.rs` and `src/docs.rs` assert the `%20` URLs. Released `lsg` binaries print these URLs and cannot be changed, which is the main reason for redirects.
- **Repository text.** `README.md`, `CONTRIBUTING.md`, `THIRD_PARTY_NOTICES.md`, `fnox.toml`, `.github/workflows/ci.yml`, `.rulesync/rules/` and `.rulesync/skills/` (and the files RuleSync generates from them, including `CLAUDE.md`, which names `lsg/How To/Finish an OpenSpec Change After Merge`), `.mise/tasks/`, `scripts/`, `docs/`, `experiments/`, and comments in `crates/logseq-gardener-sdk/`. Current specs under `openspec/specs/` and the open change `cut-ci-minutes` name pages too.
- **Archived OpenSpec changes.** They name pages in many files. They record what was true when each change merged, so they keep the old names.
- **Outside the repository.** In codekiln's encode garden, `Person/codekiln/GitHub/logseq-gardener`, `My/Dotfiles/Q/How-much-of-my-Neovim-plugin-stack-should-I-own` and `My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq` link docs URLs; archived OpenSpec changes in codekiln's dotfiles do too. GitHub issue and pull request bodies link site URLs and `blob/main/logseq-gardener-docs/pages/...` file URLs. Redirects keep the site URLs working. GitHub does not redirect a renamed file's `blob` URL, so those links break; they are old discussion and stay as written.

### Logseq parity

Logseq 0.10.15 renames a page with `rename!`, which this change does not alter; `lsg rename` reuses the plan `lsg lsp` already follows. The publisher's new diagnostic decides which published pages get a warning, so its requirement lists each page case the parity rule names. Logseq itself has no URL-safe check and no redirects, so those parts have no Logseq behaviour to match.

## Goals / Non-Goals

**Goals:**

- Every docs page with a space in its name has the hyphenated name, and every link in the repository follows.
- Every old docs URL opens the renamed page.
- A pull request that adds a docs page with a space, or another character the URL would encode, fails CI with a message naming the page and the suggested name.
- `lsg` can rename pages in any garden from the command line, so codekiln's other gardens can be converted the same way.

**Non-Goals:**

- Renaming pages in codekiln's encode garden and other gardens. The same `lsg rename` and check serve that work, which [My/Pref/Logseq/Namespaces/Should-be/Slugified](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Logseq___Namespaces___Should-be___Slugified.md) plans in phases.
- Redirects from aliases, which Issue #1154 covers.

## Decisions

### New names: hyphens in place of white space, case as written

Each run of white space becomes one hyphen. Letter case, small words such as `a`, `to` and `with`, acronyms such as `SDK` and `CLI`, and command names such as `mise` stay as written, so `lsg/How To/Use the Rust SDK` becomes `lsg/How-To/Use-the-Rust-SDK`. No docs page name has any other character the URL would encode. A rule that also changed case or small words would rename pages for reasons the principle does not state, and would differ from the hyphenated pages already in the garden.

`Diataxis/How To` becomes `Diataxis/How-To` with the rest. codekiln's encode garden, where the Diataxis convention lives, still has `Diataxis/How To`; its new pages already use `How-To`, such as `fnox/How-To/Refresh-the-Sync-Cache-After-a-Rotation`, and the encode garden's own rule renames the rest over time.

### Aliases

`Logseq Gardener`, the alias of `lsg`, keeps its space: an alias has no URL on the site, and it matches what a person types to find the page. `lsg/How To/Edit a Garden in Neovim`, the alias on `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim`, exists only to keep an old URL working; it moves to `:lsg/redirects` and the alias is removed, as [My/AI/Rule/Logseq/No Aliases Unless Asked](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Logseq___No%20Aliases%20Unless%20Asked.md) prefers.

### Journal titles: `yyyy-MM-dd`

codekiln chose `yyyy-MM-dd` for the docs garden on 2026-12-18. The docs garden sets `:journal/page-title-format "yyyy-MM-dd"`, so the journal of 2026-12-18 is titled `2026-12-18` and published at `2026-12-18/`, in place of `Dec 18th, 2026` at `Dec%2018th%2C%202026/`. The title is URL-safe, short, sorts by date and can be typed from a phone. Journal files keep their names, such as `journals/2026_12_18.md`, because `:journal/file-name-format` stays at its default. `lsg` already reads the setting, as the `journal-identity` capability states.

No docs page links a journal by its title today, so only the journals' own titles and URLs change. E adds each journal's earlier title to `:lsg/redirects`, so a journal URL shared before the change still opens the journal.

Alternatives considered: `yyyy-MM-dd-EEE` matches the encode garden's format more closely but makes the title longer; leaving the default keeps `%20` and `%2C` in every journal URL.

### Rename with a new `lsg rename` command

`lsg rename OLD NEW` applies the plan of `GardenIndex::rename_page` to the files on disk: the same edits, file renames, merge and refusals as `lsg lsp`. `--dry-run` prints the files it would change and writes nothing. It is the first `lsg` command that writes to a garden, and it prints each file it changes.

The docs rename then runs `lsg rename` for each row of `rename-map.tsv`, namespace parents first, so `lsg/How To` renames every page under it in one step.

Alternatives considered: driving `lsg lsp` from headless Neovim, as `mise run lsp:nvim-check` does, needs no new command but makes Neovim a requirement for a batch rename; a one-off script that edits files would repeat the rename rules outside `lsg`, which Issue #1062 asks to avoid. A command also gives codekiln's later conversion of the encode garden a tool that agents and scheduled tasks can run.

### Check in the publisher, turned on by the existing key

With `:lsg/url-safe-page-names true`, `lsg publish` reports one diagnostic for each page it publishes whose name is not URL-safe, naming the page and the name `url_safe_name` suggests. The docs site build already fails on any diagnostic, so CI enforces the rule with no new task, and any garden that sets the key gets the same check from the same line that turns on the editor warning.

The check covers what the build gives a URL: pages with a file, pages that only links, tags or property values name, and generated namespace pages. Journals are skipped, as in `lsg lsp`, because their names come from the journal title format; the docs garden's format, chosen below, gives them URL-safe names anyway. Aliases are skipped, because they get no URL.

Alternatives considered: a separate `mise run docs:names` task would check only the docs garden, and a test in `tests/` would check only one fixture. A rule in `AGENTS.md` alone would need someone to remember it.

### URL-safe means the URL encodes nothing

The site's readable URL keeps only letters, digits, `-`, `.`, `_` and `~` in each segment and percent-encodes every other byte. `unsafe_parts` today flags only white space and the characters Logseq escapes in a file name, so `Link a Page, Follow It` would pass as `Link-a-Page,-Follow-It` and still publish at `Link-a-Page%2C-Follow-It/`. The check flags every ASCII character the URL encodes, and the suggestion drops `,`, `'`, `!`, `(` and `)`. Letters outside ASCII, such as `é` in a person's name, stay allowed: a browser shows them as written in the address bar, and the principle does not settle them.

### Redirects from a list in `logseq/config.edn`

`:lsg/redirects` maps each old page name to its current one, such as `{"lsg/How To/Install with mise" "lsg/How-To/Install-with-mise"}`. With `--redirect-old-urls` and readable URLs, the publisher writes a redirect page at each old name's route, built like the existing digest redirects. An entry whose target is not published, or whose old route is a published page's route, fails the build.

The namespaces stay as they are, because codekiln may regroup the docs pages, such as the `How-To` namespace, once the garden uses Logseq entities; for that later round, each entry points straight at the newest name, since a chained entry fails the build, and `lsg rename` rewrites every `:lsg/redirects` target that names the renamed page.

Alternatives considered: keeping each old name as an `alias::` with Issue #1154 would add a non-URL-safe name per page to Logseq's `[[` menu; a `404.html` that guesses the hyphenated route needs JavaScript and handles only renames that changed spaces. The list is explicit, works without JavaScript and is easy to review in a pull request.

### Archived changes keep old names

Archived OpenSpec changes are records of past work, and rewriting them would make their diffs harder to follow. The rename PR leaves `openspec/changes/archive/` unchanged.

### Plan to Sunday

The Rust pull requests touch separate code and can run in parallel on Saturday; the docs rename depends on all three and lands on Sunday.

| Order | Pull request | Depends on |
| --- | --- | --- |
| A | This plan | |
| B | `lsg rename` command | A |
| C | Publisher check and wider URL-safe rule | A |
| D | `:lsg/redirects` | A |
| E | Rename the docs pages (Issue #1062) | B, C, D |
| F | Update the encode garden's links to the docs site | E deployed |

If B is late, E can rename with the editor's rename in headless Neovim. If D is late, E waits, because released binaries link the old URLs.

## Risks / Trade-offs

- [A rename misses a reference written as plain text, such as a page name in a code block or a URL in prose] → after the rename, search the repository for each old title, file name and `%20` URL outside the archive, and `tests/docs_links.rs` checks every help link against the built site.
- [`:favorites` keeps old names] → B checks whether Logseq 0.10.15's `rename!` updates `:favorites`. If it does, B makes `lsg`'s rename do the same; otherwise E updates `:favorites` by hand.
- [Two pull requests rename or add docs pages at the same time] → E lands in one pull request, and C's check catches a page with a space that merges afterwards.
- [The redirect list grows] → entries cost one small file each, and an entry can be removed once nothing links the old URL.

## Migration Plan

E deploys the renamed pages and the redirects in one site build, so no old URL is ever missing. Rolling back is reverting E; the redirects go with it.

## Open Questions

None. codekiln chose the journal title format on 2026-12-18; see the decision on journal titles.
