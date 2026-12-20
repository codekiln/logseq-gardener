## Context

### What codekiln asked for

codekiln wants the docs garden to use hyphenated page names by Sunday 2026-12-20, following [My/Principle/Referential-Transparency](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Referential-Transparency.md): a page's name, its file name and its published URL are the same text, apart from `/` becoming `___` in the file name. [Issue #1062 · Rename the docs site's pages to hyphenated names, so each URL matches its page name](https://github.com/codekiln/logseq-gardener/issues/1062) states the acceptance for the docs site, and this change is its plan.

Each new name is the old name with a hyphen in place of each space and every letter in its original case, as codekiln's [My/AI/Rule/Logseq/New-Page-Names-Follow-Referential-Transparency](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Logseq___New-Page-Names-Follow-Referential-Transparency.md) and [Logseq/Pref/Page/Name](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Pref___Page___Name.md) say: "hyphens in place of spaces, Title Case kept". The docs pages added this week already have names like this, such as `lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers`.

### What exists already

- `lsg lsp` renames a page with `textDocument/rename`: it renames the file, rewrites every link, tag, embed and property value that names the page, renames namespace children, follows `:default-home`, and merges into a page that already has the new name. The design of [the lsp-rename-page change](https://github.com/codekiln/logseq-gardener/blob/main/openspec/changes/archive/2026-11-15-lsp-rename-page/design.md) traces each step to Logseq's `rename!`.
- With `:lsg/url-safe-page-names true` in `logseq/config.edn`, `lsg lsp` warns on an open page whose name is not URL-safe and offers a quick fix that renames it ([PR #960 · warn about page names that are not URL-safe, and rename them](https://github.com/codekiln/logseq-gardener/pull/960)). Nothing outside an editor reads the key, and the docs garden does not set it.
- `lsg publish --redirect-old-urls` writes redirects from earlier digest file names and from Logseq's `#/page/<name>` links. It has no way to redirect from an earlier page name. [Issue #1154 · Redirect a page's alias URLs to the page in a site with readable URLs](https://github.com/codekiln/logseq-gardener/issues/1154) proposes redirects from aliases. The docs site does not pass the option.
- `mise run docs:site` fails on any diagnostic of `lsg publish`, and CI runs it on every pull request.

### `rename-map.tsv` lists every docs page and its new name

[`rename-map.tsv`](rename-map.tsv) lists every file in `logseq-gardener-docs/pages/` with its new title and file name, plus the namespace parents that have no file. Every new name is the old name with each run of white space replaced by one hyphen. That is also the name the `lsg lsp` quick fix suggests today, which [`url_safe_name` in `url_safe_names.rs:75`](https://github.com/codekiln/logseq-gardener/blob/cbf77b56666ccca916115cb798be5ee8e49a0bf3/crates/logseq-gardener-sdk/src/url_safe_names.rs#L75) builds. Pages whose names have no space, such as `lsg`, `Diataxis` and `contents`, keep their names. The `note` column marks the names that need a word of explanation; none of them changes the rule.

### Places that link docs pages by name or URL

Each place below links a docs page by its title, its file name or its URL, so each one changes with the rename or keeps working through a redirect.

- **Docs garden.** Page links, `tags::` values (every page carries a `Diataxis/...` kind tag), `alias::` values, embeds, and `:favorites` and `:default-home` in `logseq/config.edn`. `lsg rename` rewrites all of these, `:favorites` included.
- **Help text.** `src/help.rs` links pages through `docs::page_link`, and `tests/publish.rs`, `tests/docs_links.rs` and `src/docs.rs` assert the `%20` URLs. Released `lsg` binaries print these URLs and cannot be changed, which is the main reason for redirects.
- **Repository text.** `README.md`, `CONTRIBUTING.md`, `THIRD_PARTY_NOTICES.md`, `fnox.toml`, `.github/workflows/ci.yml`, `.rulesync/rules/` and `.rulesync/skills/` (and the files RuleSync generates from them, including `CLAUDE.md`, which names `lsg/How To/Finish an OpenSpec Change After Merge`), `.mise/tasks/`, `scripts/`, `docs/`, `experiments/`, and comments in `crates/logseq-gardener-sdk/`. Current specs under `openspec/specs/` and the open change `cut-ci-minutes` name pages too.
- **Archived OpenSpec changes.** They name pages in many files. They record what was true when each change merged, so they keep the old names.
- **Outside the repository.** In codekiln's encode garden, `Person/codekiln/GitHub/logseq-gardener`, `My/Dotfiles/Q/How-much-of-my-Neovim-plugin-stack-should-I-own` and `My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq` link docs URLs; archived OpenSpec changes in codekiln's dotfiles do too. GitHub issue and pull request bodies link site URLs and `blob/main/logseq-gardener-docs/pages/...` file URLs. Redirects keep the site URLs working. GitHub does not redirect a renamed file's `blob` URL, so those links break; they are old discussion and stay as written.

### Logseq parity

`lsg rename` applies the same rename plan as `lsg lsp`, and each step of that plan follows Logseq 0.10.15's `rename!`, as [the design of the lsp-rename-page change](https://github.com/codekiln/logseq-gardener/blob/main/openspec/changes/archive/2026-11-15-lsp-rename-page/design.md) shows step by step. Logseq has no URL-safe check and no redirects, so the publisher check and `:lsg/redirects` have no Logseq behaviour to match.

## Goals / Non-Goals

**Goals:**

- Every docs page with a space in its name has the hyphenated name, and every link in the repository follows.
- Every old docs URL opens the renamed page.
- A pull request that adds a docs page with a space, or another character the URL would encode, fails CI with a message naming the page and the suggested name.
- `lsg` can rename pages in any garden from the command line, so codekiln's other gardens can be converted the same way.

**Non-Goals:**

- Renaming pages in codekiln's encode garden and other gardens. The same `lsg rename` and check serve that work, which codekiln plans in phases in [My/Pref/Logseq/Namespaces/Should-be/Slugified](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Logseq___Namespaces___Should-be___Slugified.md).
- Redirects from aliases, which [Issue #1154 · Redirect a page's alias URLs to the page in a site with readable URLs](https://github.com/codekiln/logseq-gardener/issues/1154) proposes.

## Decisions

### New names: hyphens in place of white space, case as written

Each run of white space becomes one hyphen. Letter case, small words such as `a`, `to` and `with`, acronyms such as `SDK` and `CLI`, and command names such as `mise` stay as written, so `lsg/How To/Use the Rust SDK` becomes `lsg/How-To/Use-the-Rust-SDK`. No docs page name has any other character the URL would encode. A rule that also changed case or small words would rename pages for reasons the principle does not state, and would differ from the hyphenated pages already in the garden.

`Diataxis/How To` becomes `Diataxis/How-To` with the rest. codekiln's encode garden, where the Diataxis convention lives, still has `Diataxis/How To`; its new pages already use `How-To`, such as `fnox/How-To/Refresh-the-Sync-Cache-After-a-Rotation`, and the encode garden's own rule renames the rest over time.

### Aliases keep their spaces; an alias kept only for an old URL becomes a redirect

`Logseq Gardener`, the alias of `lsg`, keeps its space: an alias has no URL on the site, and it matches what a person types to find the page.

`lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` carries the alias `lsg/How To/Edit a Garden in Neovim` only so that its old URL keeps working. The docs rename pull request deletes that alias and adds the old name to `:lsg/redirects`, which keeps the URL working and takes the name out of Logseq's `[[` menu, as codekiln asks in [My/AI/Rule/Logseq/No Aliases Unless Asked](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Logseq___No%20Aliases%20Unless%20Asked.md).

### Journal titles: `yyyy-MM-dd`

codekiln chose `yyyy-MM-dd` for the docs garden on 2026-12-18. The docs garden sets `:journal/page-title-format "yyyy-MM-dd"`, so the journal of 2026-12-18 is titled `2026-12-18` and published at `2026-12-18/`, in place of `Dec 18th, 2026` at `Dec%2018th%2C%202026/`. The title is URL-safe, short, sorts by date and can be typed from a phone. Journal files keep their names, such as `journals/2026_12_18.md`, because `:journal/file-name-format` stays at its default. `lsg` already reads the setting, as the `journal-identity` capability states.

No docs page links a journal by its title today, so only the journals' own titles and URLs change. The pull request that renames the docs pages also adds each journal's earlier title to `:lsg/redirects`, so a journal URL shared before the change still opens the journal.

Alternatives considered: `yyyy-MM-dd-EEE` matches the encode garden's format more closely but makes the title longer; leaving the default keeps `%20` and `%2C` in every journal URL.

### Rename with a new `lsg rename` command

`lsg rename OLD NEW` writes to disk the rename plan that [`GardenIndex::rename_page` in `index/rename.rs:676`](https://github.com/codekiln/logseq-gardener/blob/cbf77b56666ccca916115cb798be5ee8e49a0bf3/crates/logseq-gardener-sdk/src/index/rename.rs#L676) already builds for `lsg lsp`: the same edits, file renames, merge and refusals. `--dry-run` prints the files it would change and writes nothing. It is the first `lsg` command that writes to a garden, and it prints each file it changes.

A worker renames the docs pages with `lsg rename`, namespace parents first. Renaming `lsg/How To` to `lsg/How-To` also renames the pages under it, so `lsg/How To/Install with mise` becomes `lsg/How-To/Install with mise`. The worker then renames each of those pages to its title in `rename-map.tsv`, such as `lsg/How-To/Install-with-mise`.

Alternatives considered: driving `lsg lsp` from headless Neovim, as `mise run lsp:nvim-check` does, needs no new command but makes Neovim a requirement for a batch rename; a one-off script that edits files would repeat the rename rules outside `lsg`, which codekiln asked to avoid in [Issue #1062 · Rename the docs site's pages to hyphenated names, so each URL matches its page name](https://github.com/codekiln/logseq-gardener/issues/1062). A command also gives codekiln's later conversion of the encode garden a tool that agents and scheduled tasks can run.

### `lsg rename` updates `:favorites` in place

Logseq 0.10.15 updates `:favorites` when it renames a page: [`rename-page-aux` in `page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L507-L510) removes the old name and puts the new name, in lower case, at the front of the list. `lsg rename` gives the entry the page's new name, as written, in the entry's own place, and renames the entries for pages under a renamed namespace too. A person who arranged their favorites finds them in the same order after the docs rename. Logseq's way would move each renamed page to the front, so renaming many pages would reverse the list. Each entry also keeps the letter case the page's name has in every link. A merge leaves `:favorites` alone, as Logseq's `merge-pages!` does.

### `lsg publish` reports page names that are not URL-safe when `:lsg/url-safe-page-names` is on

With `:lsg/url-safe-page-names true`, `lsg publish` reports one diagnostic for each page it publishes whose name is not URL-safe, naming the page and the name `url_safe_name` suggests. The docs site build already fails on any diagnostic, so CI enforces the rule with no new task, and any garden that sets the key gets the same check from the same line that turns on the editor warning.

The check covers every page the build gives a URL: a page with a file, a page that exists only because a link, a tag or a property value names it, and a namespace page the build generates. The check skips journals, as `lsg lsp` does, because the journal title format names them; with the docs garden's `yyyy-MM-dd` format their names are URL-safe anyway. It also skips aliases, which get no URL.

Alternatives considered: a separate `mise run docs:names` task would check only the docs garden, and a test in `tests/` would check only one fixture. A rule in `AGENTS.md` alone would need someone to remember it.

### A URL-safe name uses only letters, digits, `-`, `.`, `_` and `~`

`lsg publish` percent-encodes every other character when it links a page by its readable URL. Today [`unsafe_parts` in `url_safe_names.rs:27`](https://github.com/codekiln/logseq-gardener/blob/cbf77b56666ccca916115cb798be5ee8e49a0bf3/crates/logseq-gardener-sdk/src/url_safe_names.rs#L27) flags only white space and the characters Logseq escapes in a file name. A name such as `Link-a-Page,-Follow-It` passes that check, and `lsg publish` links it as `Link-a-Page%2C-Follow-It/`. The wider check flags every ASCII character that `lsg publish` encodes, and the suggested name drops `,`, `'`, `!`, `(` and `)`. Letters outside ASCII, such as the `é` in a person's name, stay allowed: a browser shows them as written in the address bar. codekiln's principle does not yet say whether they belong in a page name.

### Redirects from a list in `logseq/config.edn`

`:lsg/redirects` maps each old page name to its current one, such as `{"lsg/How To/Install with mise" "lsg/How-To/Install-with-mise"}`. With `--redirect-old-urls` and readable URLs, the publisher writes a redirect page at each old name's route, built like the existing digest redirects. An entry whose target is not published, or whose old route is a published page's route, fails the build.

When `lsg rename` renames a page that a `:lsg/redirects` entry points at, it changes the entry to the page's new name. The publisher fails the build on an entry whose target is not a published page, so this update keeps the build passing when codekiln renames docs pages again, such as moving the `How-To` pages into another namespace.

Alternatives considered: keeping each old name as an `alias::` and redirecting it as [Issue #1154 · Redirect a page's alias URLs to the page in a site with readable URLs](https://github.com/codekiln/logseq-gardener/issues/1154) proposes would add a non-URL-safe name per page to Logseq's `[[` menu; a `404.html` that guesses the hyphenated route needs JavaScript and handles only renames that changed spaces. The list is explicit, works without JavaScript and is easy to review in a pull request.

### Archived changes keep old names

Archived OpenSpec changes are records of past work, and rewriting them would make their diffs harder to follow. The rename PR leaves `openspec/changes/archive/` unchanged.

### Order of the pull requests: Rust changes on Saturday, the docs rename on Sunday

Workers can write the `lsg rename`, publisher check and redirects pull requests in parallel on Saturday, because each changes different files. The docs rename needs all of them and merges on Sunday.

| Pull request | Issue | Depends on |
| --- | --- | --- |
| This plan | [#1062](https://github.com/codekiln/logseq-gardener/issues/1062) | |
| `lsg rename` command | [#1207](https://github.com/codekiln/logseq-gardener/issues/1207) | This plan |
| Publisher check and wider URL-safe rule | [#1208](https://github.com/codekiln/logseq-gardener/issues/1208) | This plan |
| `:lsg/redirects` | [#1209](https://github.com/codekiln/logseq-gardener/issues/1209) | This plan |
| Rename the docs pages | [#1062](https://github.com/codekiln/logseq-gardener/issues/1062) | `lsg rename`, publisher check, redirects |
| Update the encode garden's links to the docs site | [#1210](https://github.com/codekiln/logseq-gardener/issues/1210) | The docs rename, deployed |

If the `lsg rename` pull request is late, the docs rename can use the editor's rename in headless Neovim. If the redirects pull request is late, the docs rename waits, because released `lsg` binaries print the old URLs.

## Risks / Trade-offs

- [A rename misses a reference written as plain text, such as a page name in a code block or a URL in prose] → after the rename, search the repository for each old title, file name and `%20` URL outside the archive, and `tests/docs_links.rs` checks every help link against the built site.
- [Two pull requests rename or add docs pages at the same time] → The docs rename lands in one pull request, and the publisher check fails CI for any page with a space that merges after it.
- [The redirect list grows] → entries cost one small file each, and an entry can be removed once nothing links the old URL.

## Migration Plan

The docs rename pull request deploys the renamed pages and the redirects in one site build, so every old URL keeps working. Reverting that pull request rolls back both.

## Open Questions

None. codekiln chose the journal title format on 2026-12-18; see the decision on journal titles.
