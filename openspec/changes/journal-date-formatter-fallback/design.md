## Context

`GardenSettings::parse` walks `config.edn`'s top-level keys in file order and sets `journal_title_format` when it meets `:journal/page-title-format`. Every feature that names a journal reads that one field, so the fallback belongs in the parser alone.

## Goals / Non-Goals

**Goals:**

- Match Logseq 0.10.15's choice of title format: `:journal/page-title-format`, then `:date-formatter`, then `MMM do, yyyy`.

**Non-Goals:**

- Writing `:date-formatter` back to the file, or warning that the key is old. Logseq reads it without comment.

## Decisions

- **Apply the fallback after the loop.** The keys can appear in either order in the file, so the parser keeps the `:date-formatter` value aside and uses it only when no `:journal/page-title-format` was read. Choosing at the moment a key is met would depend on key order.
- **A `:journal/page-title-format` that is present wins, even when `lsg` can't use it.** Logseq's `or` takes the newer key whenever it is not `nil`, so an unsupported pattern there still hides `:date-formatter` in Logseq. `lsg` keeps its current handling: the default plus a diagnostic. An explicit `nil` counts as missing, as `or` treats it.
- **Validate `:date-formatter` the same way as the newer key.** A value that is not a string or has an unsupported token gives the default and a diagnostic naming `:date-formatter`, only when that key is the one in use.

## Risks / Trade-offs

- [A garden sets both keys and expects `:date-formatter`] → Logseq ignores it too, so `lsg` matches what the reader sees in Logseq.
