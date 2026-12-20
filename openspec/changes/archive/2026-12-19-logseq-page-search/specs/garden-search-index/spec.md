## ADDED Requirements

### Requirement: Logseq's page search

The SDK and the published browser engine SHALL share one page search, a port of Logseq 0.10.15's [`page-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search.cljs), used by completion of page names, `lsg search` and the published site's search. For a list of names and a query it SHALL:

- normalize each name and the query as Logseq's `search-normalize` does: lower case, Unicode NFKC, and the accents removed that remove-accents 0.4.2 removes;
- remove from the query the characters Logseq's `clean-str` removes: space, `\`, `/`, `_`, `(` and `)`;
- score each name as Fuse.js 6.4.6 does with the key `name`, threshold 0.5, distance 1024 and a minimum match length of 1, including its search in 32-character pieces for a longer query, and keep the 100 best, ordered by score and then by the name's place in Logseq's index;
- keep the first of the names whose trimmed normalized forms are equal; and
- keep a name only when the normalized query's characters appear in its normalized form in order.

A name's place in Logseq's index SHALL be its place in a ClojureScript 1.11 hash set of one-name vectors, which is what Logseq's [`get-pages`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L114-L122) query returns through Datascript 1.5.3: the order of ClojureScript's `hash` of `[name]`, read five bits at a time from the lowest bits, whatever order the names were given in.

Each tool SHALL search its own list of names: completion searches every name Logseq's `[[` menu offers, and `lsg search` and the published site search the published pages and their aliases. A fixture of names and queries, with the results the real Fuse.js 6.4.6 and remove-accents 0.4.2 give, SHALL run against the Rust and browser ports and fail the build when either differs.

#### Scenario: Both ports match Fuse.js

- **WHEN** the page search fixture, regenerated with `mise run search:page-fixture`, runs against the Rust port and the browser port
- **THEN** both return the fixture's names in the fixture's order for every query

#### Scenario: Ties go to the earlier name in Logseq's index

- **WHEN** more than 100 names start with the query `log`, so that Fuse.js gives them the same score
- **THEN** the 100 names kept are the ones that come first in ClojureScript hash set order, as Logseq's `[[` menu showed them for `log` on logseq-encode-garden

#### Scenario: Accents and letter case

- **WHEN** the query `cafe creme` runs over the name `Café Crème`, and the query `CAFÉ` over the name `café`
- **THEN** each query finds its name

#### Scenario: Blank query

- **WHEN** the query is empty or holds only spaces
- **THEN** no name is found

#### Scenario: A query longer than 32 characters

- **WHEN** the query is a page name longer than 32 characters that the list holds
- **THEN** that name is found first
