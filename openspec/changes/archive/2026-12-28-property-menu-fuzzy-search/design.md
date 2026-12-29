## Context

Logseq 0.10.15 builds its property menus in `frontend.search`:

- [`property-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search.cljs#L191-L202) takes the keys from [`get-all-properties`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1394-L1405), which sorts them. It cleans the typed text with `clean-str`, which lower-cases it and drops spaces, brackets, slashes, underscores and parentheses. When the cleaned text is blank it returns every key in sorted order; otherwise it returns `(fuzzy-search properties q :limit 100)`.
- [`property-value-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search.cljs#L204-L215) does the same with the sorted values from [`get-property-values`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1422-L1443).
- [`fuzzy-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search.cljs#L79-L90) normalizes the query and each item with `search-normalize` (lower case, NFKC, accents removed, on by default), scores each item with [`score`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search.cljs#L51-L77), drops the zeros and sorts by score, high first. ClojureScript's `sort-by` is stable, so equal scores keep the sorted order.

lsg already ports `score` as `search::fuzzy_score` and `search-normalize` as `page_search::search_normalize` for page search. It ranks property candidates with the page-name ranking in `completion::matched`: groups for an exact and a prefix match, then the score, then the number of lines that write the candidate.

Two ways to close the gap were weighed:

- **Port the menu's ranking.** Reuse the ported `score` and `search-normalize`, and sort as `fuzzy-search` does. The result matches the app wherever the inputs match.
- **Tune the page-name ranking.** Keep the groups and adjust the tie-breaks. Every tweak would need a check against the app, and the groups would still put a prefix match above a higher-scoring candidate where Logseq does not.

The port is smaller and follows [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md).

## Goals / Non-Goals

**Goals:**

- Property key and value candidates come in the order Logseq 0.10.15's menus show.

**Non-Goals:**

None.

## Decisions

### Rank with `fuzzy-search`, ties in sorted order

A new helper takes the candidates in sorted order, cleans the typed text, returns them all when it is blank, and otherwise scores each with `fuzzy_score(normalized query, normalized item)`, drops zeros and sorts by score with a stable sort. Sorted order compares UTF-16 code units, as JavaScript's `compare` does for strings and keywords. This replaces `counted` for property candidates; `matched` stays for page names.

### Keep the candidates lsg already chooses

The ranking changes; the set of candidates does not. lsg still leaves out hidden keys and the key or value written once that equals the typed text, which is the line being typed. Logseq's menu reads the database, where the line being typed is not yet saved, so leaving that line out matches what the app shows.

### Leave the limit to the caller

`fuzzy-search` takes at most 100. The language server already asks for at most 100 candidates and reports a longer list as partial, so the helper returns every match and the caller cuts it.

### Keep the count of uses on each candidate

Each property candidate still carries how many lines write it, which the editor can show beside the label. Only the order stops depending on it.

## Risks / Trade-offs

- [A common key that scores lower now sorts below a rare one] → This is what Logseq shows; parity is the goal.
- [The app's order for a larger garden is not checked by hand] → The scenarios check the order the source code gives on small gardens, including the one #1260 recorded from the app.
