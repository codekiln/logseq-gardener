## Context

Logseq 0.10.15 reads a property value's links and tags as references for every key. For a key in [`separated-by-commas?`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/text.cljs#L141-L163), it also splits the plain text of the value on commas and reads each part as a page name. That set is `alias`, `aliases` and `tags` together with the keys of the garden's `:property/separated-by-commas`. A value in double quotes stays text.

The garden index reads `alias::`, `aliases::` and `tags::` this way in `occurrences::extract`, which records each bare name as a `PropertyValue` occurrence. Definition, references, document highlights, rename, semantic tokens and the code action that creates a page all work from the occurrences. Completion in those values offers one page name of the list. `GardenIndex` reads `GardenSettings` before it parses any file, and `lsg lsp` reads the whole garden again when `logseq/config.edn` changes.

## Goals / Non-Goals

**Goals:**

- In Neovim, a bare name in the value of a key the garden lists in `:property/separated-by-commas` behaves like a name in `tags::`: it is coloured as a page, `gd` opens the page, the page's references list the line, and completion after a comma offers page names.
- A change to the setting takes effect with no restart.

**Non-Goals:**

- Published sites and the `lsg` commands other than `lsg lsp`, such as reference-only pages in a published site. They read these values as before; [Issue #880](https://github.com/codekiln/logseq-gardener/issues/880) leaves them to a later issue.

## Decisions

### Pass the keys into the parse of each document

`occurrences::extract` takes the garden's extra keys, and `GardenIndex` passes `settings.comma_separated_properties` when it parses a file. The occurrences are computed once per parse and every request reads them, so adding the keys there gives every feature the names at once. Looking the keys up at request time would mean changing each feature that reads occurrences. When `logseq/config.edn` changes, `GardenIndex::reload` already parses every document again with the new settings, so the occurrences never hold old keys.

### Read the setting beside `:block-hidden-properties`

`garden_config::parse` already reads `:block-hidden-properties`, a set of keywords, in lower case. `:property/separated-by-commas` has the same shape, so the same code reads both and reports a value that is not a collection of keywords. Logseq lower-cases each property key when it parses a file, so keys compare in lower case.

### Refresh semantic tokens when the keys change

Since [PR #860 — colour open pages again when :block-hidden-properties changes](https://github.com/codekiln/logseq-gardener/pull/860), the server sends `workspace/semanticTokens/refresh` after it reads the settings again and the hidden properties changed. A change to the comma-separated keys changes the tokens too, so `tokens::refresh` compares both settings with their values before the reload.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on a scratch garden whose `logseq/config.edn` writes `:property/separated-by-commas #{:Authors}` and whose `pages/Notes.md` writes `- Book` with `authors:: Ann Lee, Bo Chen` and `editor:: Cy Day` under it:

- `vim.inspect_pos` drew `Ann Lee` and `Bo Chen` with `@lsp.type.class.markdown`, and `Cy Day` had no token.
- `textDocument/definition` on `Ann Lee` answered with `pages/Ann Lee.md`.
- Completion after `authors:: Ann Lee, Fru` offered the page `Fruit` first.

The installed v0.0.83 drew no token on either name and answered no definition or completion there.

The encode garden writes no `:property/separated-by-commas`. Five loads of it with the branch read 10,216 pages and journals in 2,507 ms at the median, against 2,480 ms for the v0.0.92 release, which is built with link-time optimization. With `#{:type :see-also}` added to a copy of its settings, the branch read it in 2,557 ms.

## Risks / Trade-offs

- [A garden lists a key whose values are prose with commas, such as `description`] → Each part becomes a page link, which is what Logseq shows for that garden as well.

## Resolved Questions

### 1 - Does a key in the setting split the value of a page's first block too?

Yes. Logseq's `parse-property` reads page properties and block properties with the same function, and the index reads both through `property_value`.

### 2 - What happens to `alias::` if the garden's setting leaves it out?

`alias`, `aliases` and `tags` stay comma-separated. Logseq takes the union of its own keys and the setting, and the config template's example `#{:alias :tags}` changes nothing.

## Open Questions

None.
