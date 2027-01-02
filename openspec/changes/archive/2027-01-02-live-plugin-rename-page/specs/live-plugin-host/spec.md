## ADDED Requirements

### Requirement: Renaming a page from a plugin

In the live web view, the host SHALL provide `host.renamePage(oldName, newName)`, which renames the page `oldName` names to `newName`, as Logseq 0.10.15's `logseq.Editor.renamePage` runs `rename!` ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L578-L579), [page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs)), and returns a promise. The host SHALL trim both names, as `rename!` does. `lsg lsp` SHALL find the page as `host.getPage` finds it, plan the rename as `textDocument/rename` plans it, renaming the page's file, its namespace children and every link, tag and property value that names it, or merging it into a page that already has the new name, and send the plan to Neovim as one `workspace/applyEdit` with no question, as Logseq asks none. The Neovim whose buffer holds the page's file SHALL apply the edit, or, when none holds it, the Neovim that opened the live view last. The edit SHALL reach every file it changes, whether a buffer holds the file or not, and leave each one unsaved. When Neovim has applied the edit, the promise SHALL settle with `{ landed: true }`. When the edit gives the file of the page the view shows a new name, or merges that page into another, the browser SHALL then go to that page's new address; otherwise the browser SHALL stay on its page. A published site's host SHALL NOT provide `renamePage`.

The call SHALL settle otherwise in these cases:

- A new name equal to the page's name SHALL change nothing and settle with `{ landed: true }`.
- An empty new name SHALL show the error "Please use a valid name, empty name is not allowed!", as Logseq does, send nothing, and settle with `{ landed: false, reason: "refused" }`.
- A name that finds no page, a name that finds a page with a file only through an alias, and a rename `textDocument/rename` refuses, such as a new name that is a journal date or a page another Neovim holds with unsaved changes, SHALL send nothing, log a warning under the plugin's id with the reason, and settle with `{ landed: false, reason: "refused" }`.
- A rename Neovim doesn't apply, and a call with no Neovim connected, SHALL settle with `{ landed: false, reason: "refused" }`.
- A rename Neovim doesn't answer in time SHALL settle with `{ landed: false, reason: "timeout" }`.

The page cases of Logseq parity, with the page each name finds:

- a page with a file, a namespace parent with a file, and a name in a different letter case from the page's title find that page, and the rename takes its file;
- a page only a link, a tag or a property value names, and a namespace parent with no file, are renamed by their references alone, as Logseq renames a page with no file;
- an alias is refused, because Logseq renames the alias's own page, which `lsg` doesn't keep;
- a journal, with a file or without one, follows `textDocument/rename`, which refuses a journal without a file and a new name that is a journal date;
- a page hidden by `public:: false` is renamed like any other, since `public::` only keeps it out of a published site; a page hidden by `:hidden` finds no page, as `host.getPage` finds none, and is refused;
- a property key's page and the pages Logseq makes in every graph, such as `TODO`, are renamed by their references, as `textDocument/rename` plans them: `[[TODO]]` changes and a task's `TODO` marker stays.

#### Scenario: Rename a page no buffer holds

- **WHEN** the view shows `Fruit`, `pages/Apple.md` and its namespace child `pages/Apple___Red.md` are in no buffer, `pages/Orchard.md` links both, and a plugin calls `host.renamePage("apple", "Pear")`
- **THEN** the view's Neovim gets one edit that gives the files the names `Pear` and `Pear/Red` and changes Orchard's links, the promise settles with `landed: true`, and the browser stays on `Fruit`

#### Scenario: Rename the page the view shows

- **WHEN** a plugin calls `host.renamePage("FRUIT", "Pear")` while the view shows `Fruit`
- **THEN** the Neovim that holds `Fruit` renames it and the links to it, and the browser goes to `Pear`

#### Scenario: Rename the namespace parent of the page the view shows

- **WHEN** the view shows `Tree/Fruit`, `Tree` has no file, and a plugin calls `host.renamePage("tree", "Plant")`
- **THEN** the file of `Tree/Fruit` gets the name of `Plant/Fruit`, and the browser goes to `Plant/Fruit`

#### Scenario: Rename a page only links name

- **WHEN** only `[[Apple]]` and `#apple` in `Orchard` name `Apple`, and a plugin calls `host.renamePage("Apple", "Pear")`
- **THEN** Orchard holds `[[Pear]]` and `#Pear`, and no file is made

#### Scenario: Merge with no question

- **WHEN** `Apple` and `Pear` each have a file, and a plugin calls `host.renamePage("Apple", "pear")`
- **THEN** no dialog opens, `pages/Apple.md` is gone, and `pages/Pear.md` holds the blocks of both

#### Scenario: An empty name

- **WHEN** a plugin calls `host.renamePage("Pear", " ")`
- **THEN** the view shows "Please use a valid name, empty name is not allowed!", Neovim receives no request, and the promise settles with `landed: false` and reason `refused`

#### Scenario: A rename lsg refuses

- **WHEN** a plugin calls `host.renamePage` with a name no page has, with an alias, or with a new name that is a journal date
- **THEN** Neovim receives no request, the browser's console shows a warning that names the plugin and the reason, and the promise settles with `landed: false` and reason `refused`
