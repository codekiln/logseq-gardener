## Context

`lsg.openPage`, from the `lsp-open-page-by-name` change, shows a page by its name: a title or alias leads to the page's file, and any other name to the file Logseq would create. The `lsp-url-safe-page-names` change added the garden setting `:lsg/url-safe-page-names`, a warning on a page whose name is not URL-safe, and `url_safe_name`, which suggests a hyphenated name such as `Pear-tart` for `Pear tart`. The two changes landed separately, so `:Lsg page` could create a page that the warning then marks.

## Goals / Non-Goals

**Goals:**

- Ask which name to use before a page with an unsafe name is made, in a garden that asks for URL-safe names.
- Keep `lsg.openPage` the same for a garden without the setting, for a page that has a file, and for an alias or a journal.

**Non-Goals:**

- Renaming a page that already has an unsafe name; the quick fix from `lsp-url-safe-page-names` does that.
- Checking names that completion after `[[` writes; a link creates no file.

## Decisions

### The server decides, the client asks

The server already knows the setting and the suggestion, so `lsg.openPage` answers with `unsafe` and `suggestion` and shows nothing. The client then asks the person and calls `lsg.openPage` again with the choice and `{"keepName": true}`. The alternative, a client that checks names itself, would copy the URL-safe rule into Lua and drift from the server's rule.

### `keepName` covers the suggestion too

The client sends `keepName` with either choice. The suggestion is URL-safe, so the flag changes nothing for it, and the client needs one code path.

### A null suggestion still asks

When `url_safe_name` finds no obvious change, the answer holds `suggestion: null`. The plugin then offers only the typed name, so the person can still open it, or cancel and type another.

## Risks / Trade-offs

- An older client that ignores `unsafe` sees no document open for an unsafe name in such a garden. Only gardens that turn the setting on are affected, and lsg's plugin ships with the server in the same release.
