## Context

`old_urls.rs` already maps each alias of one published page to that page's route in `lsg-old-urls.json`, which the `#/page/<name>` script reads. It writes redirect files only for `p-<digest>.html` names and for `:lsg/redirects` entries.

Logseq 0.10.15 opens an alias's source page when someone follows a link to an alias that has no page of its own: `get-redirect-page-name` calls `get-alias-source-page` in [`frontend/db/model.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs), which takes the first page that lists the alias when several do.

## Goals / Non-Goals

**Goals:**

- An alias URL opens the page, as an alias link does in Logseq.
- Alias redirects never replace a page, a generated file or a listed redirect, and never fail a build.

**Non-Goals:**

- Redirecting an alias that names more than one page. Logseq's choice among them depends on its database order, which the build cannot reproduce.
- Redirects without readable URLs, where pages have no URL made from their name.

## Decisions

- **Skip, don't fail, on a taken URL.** A `:lsg/redirects` entry fails the build when its URL is taken, because the author wrote it for the site. An alias is written for Logseq, and failing a site build over one would make authors remove aliases Logseq needs. So an alias whose URL is taken is left out quietly. The alternative, a diagnostic per skipped alias, would fail `docs:site`, which fails on any diagnostic, for an alias that is working as intended, such as one that differs from its page's title only in letter case.
- **Use authored aliases.** The redirect's URL comes from the alias as the author spelled it, through `page_alias_spellings`, so the URL matches the link a reader saw.
- **Keep the published folder spelling.** When an alias's folder matches a folder of a published route except in letter case, the redirect uses the published spelling. On a case-insensitive file system the two folders are one, and on a case-sensitive host the redirect would otherwise land in a second folder.
- **Listed redirects win.** Alias redirects are planned after `:lsg/redirects` entries and skip a URL an entry already holds, since the entry is the author's explicit choice.

## Risks / Trade-offs

- [An alias the author forgot about gets a URL] → The redirect only opens a page the site already publishes, and it carries `noindex`.
- [A skipped alias gives no sign] → The `#/page/<name>` script still resolves it, and the unit tests list each case that is skipped.
