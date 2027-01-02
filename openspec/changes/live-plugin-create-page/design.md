## Decision

`host.createPage(name, properties, { redirect, createFirstBlock, format, journal })` finds the page first, with `host.getPage`'s rules, and answers with it when it exists. Otherwise `lsg lsp` writes the page's file at once when Logseq 0.10.15 would write one, which is when the call gives properties, and answers with the page. With `redirect`, the Neovim that leads the live view opens the page's file, as a click on a link to the page does, and the browser goes to the page.

This differs from the issue, which asked to put the new page's text in an unsaved Neovim buffer when `redirect` is on. Logseq writes the file whether or not it redirects, as Context shows, so `lsg` writes it in both cases. Writing the file in both cases also lets the browser show the page, which it can only do for a page that has a file or that another page names.

## Context

What Logseq 0.10.15 does:

- `create_page` answers with the page `get-page` finds for the name as given, changing nothing. Otherwise it calls `page-handler/create!` with `redirect?` and `create-first-block?` both true unless the call passes `false`, then answers with the page ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L555-L570)).
- `create!` trims the title, takes off `[[ ]]`, leading `#` and slashes at either end, and makes the page, and the namespace parents of a name with `/`, in the database. It changes only a page that is still empty: the last page gets a properties block when `properties` is not empty. With `create-first-block?`, a page that is still empty gets an empty block; `page-empty?` asks whether any block's left is the page, and the properties block's left is the page, so a page with properties gets no empty block. With `redirect?`, the app goes to the page, even one that already had blocks ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L125-L175), [model.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L875-L885), [editor.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L658-L674)).
- The properties block's text comes from `insert-properties`, in the order of the plugin's object: each key in lower case with spaces as `-`, and a list value as each distinct item in `[[ ]]`, joined with `, ` ([property.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L318-L334)).
- The database change queues a file write for each changed page, which runs shortly after. `do-write-file!` writes nothing for a page with no blocks, or for a page with no file whose only block is empty ([outliner/file.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/file.cljs#L45-L70)). The file goes in the journals folder for a journal title and in the pages folder otherwise ([file/core.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/file/core.cljs#L113-L140)).
- A properties block is written as its property lines and a line break ([file/core.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/file/core.cljs#L33-L111)). So `createPage('Book', { author: 'Ann' })` writes `pages/Book.md` as the line `author:: Ann`, whatever `createFirstBlock` says.
- So Logseq writes the new page's file exactly when the call gives properties, with or without `redirect`. The exception is a garden whose `:file/name-format` is `:legacy`: for a title that doesn't survive the trip to a file name and back, and that isn't a `journal`, Logseq adds a `title::` property and writes the file even with no properties. A page made with no properties lives only in Logseq's database until the person types in it; the namespace parents it makes never get files.

I checked this in Logseq's source at the `0.10.15` tag, not in the app.

In `lsg`, a page that no file holds and nothing names is not a page, so a later `host.getPage` for a page made without properties answers `null` until the person writes in it. The live view prepares the site again shortly after any file changes, and only a prepared site knows a new file's route.

## Goals / Non-Goals

**Goals:**

- A Logseq plugin's `createPage` calls work with the same arguments and answers.
- `lsg` writes the same file Logseq writes, at the same path, and never overwrites a file or a buffer.

**Non-Goals:**

- Org-mode pages. `lsg` gardens are Markdown, so a `format` other than `markdown` makes nothing and answers `null`.
- Keeping a page made without properties in the index. Logseq loses it too when it reads the graph again.
- `createPage` in a published site, which can't write files.
- The `title::` property Logseq adds in a garden with the `:legacy` file-name format. `lsg` writes those gardens' new pages as it writes any other's, and the reference page says so.

## Decisions

### The server finds, writes and opens

`host.createPage` sends one `POST /_lsg/live/create-page` with the name, the properties and the options. The server reads the properties as a list of pairs, not a map, because `serde_json`'s map sorts its keys and Logseq keeps the plugin's order. The main loop of `lsg lsp` finds the page with `pages::find`, the function `host.getPage` uses, with the name as given, as Logseq's `get-page` does. Then it cleans the title as `create!` does. A cleaned title that finds a page with a file, such as `[[Fruit]]`, answers with that page and opens it with `redirect`, as `create!` leaves a page with blocks alone and still goes to it. A page the cleaned title finds without a file, such as one only a link names, is empty in Logseq, so it gets the properties. Otherwise it picks the path `lsg` gives a new page of that title, the same path a new page's link opens, writes the file with `create_new` so an existing file is never replaced, and reads it into the index at once, so the answer and the next `host.getPage` see the page. The answer then comes from `pages::find` again, or, for a page with no file, from the same shape built for the title.

The alternative, writing the file from the browser through an edit of an unsaved buffer, would need a Neovim to hold the page, and the issue's case without `redirect` has none.

### Refuse a path an editor holds

When any Neovim has a buffer at the new page's path, such as one a person opened from a new page's link and hasn't saved, `lsg lsp` writes nothing and answers `null`. Writing under that buffer would leave the buffer and the file disagreeing. A buffer with text already makes the page exist, so `find` answers with it first; only an empty buffer reaches this refusal.

### Redirect through the link's request

With `redirect`, the main loop opens the file in the Neovim that leads the view, through the same `visit` a click on a link uses, so it happens only while following is on, as every other move from the browser to Neovim does. The HTTP thread then asks the site thread for the page's route. The site thread answers after it has prepared the garden again, when a file change is waiting, so the route of the new file exists. The browser goes to the route through `live.js`, which marks it as the page it is leaving for, as the journal keys do. A page with no file has no route, so the browser stays, and Neovim still opens the page, ready to write in.

### Properties as Logseq writes them

The server writes the properties in the order the plugin gave them: the key in lower case with spaces as `-`, a string, number or boolean as text, and a list as each distinct item in `[[ ]]` joined with `, `. A key that is empty or holds `:` or a line break, a value that is an object or holds a line break, and `null` values are left out, since Logseq would write a line that doesn't parse back. `createFirstBlock` and `journal` change nothing in the file Logseq writes outside the legacy file-name format, so `lsg` ignores them.

## Risks / Trade-offs

- [The site takes a moment to prepare again on a large garden] → The HTTP thread waits up to five seconds for the route, and without one the browser stays on its page; Neovim still opens the new page.
- [Following is off] → Neovim doesn't open the page, as with a click on a link; the browser still goes there.
- [A plugin expects a page made without properties to stay] → The reference page says a later `getPage` finds it only once someone writes in it or a link names it.
- [The main loop is busy past the five-second wait, such as while reading a large garden again] → The plugin gets `null` although the file may be written. The reference page says a `null` can mean the server didn't answer.

## Migration Plan

None. The call is new.
