## Context

Logseq keeps favorites as page names in the top-level `:favorites` vector of `logseq/config.edn`. Its left sidebar lists each string that names a page, and `toggle-favorite!` adds the current page at the front of the vector or removes every entry that matches it without regard to letter case, then saves the file. `lsg` already reads `:favorites` for the published sidebar (`GardenSettings::favorites`) and already rewrites entries of the vector when a page is renamed (`garden_config::renamable_names`), but nothing in Neovim lists them or changes them.

## Goals / Non-Goals

**Goals:**

- List the favorites in Neovim and open one, as the left sidebar does.
- Add the current page to the favorites or take it out, writing `logseq/config.edn` as Logseq does, with one key a person can remember.

**Non-Goals:**

- Reordering favorites, which Logseq does by dragging in the sidebar. A person reorders the vector by editing `logseq/config.edn`.
- Showing or hiding a sidebar. Neovim has none; the picker takes its place.

## Decisions

### One key, `\F`, whose first row toggles the page

`.rulesync/rules/logseq-to-lazyvim.md` maps a list to a picker and a setting in `config.edn` to the same setting. A separate key for the toggle would be one more key to learn. Instead `\F` opens the picker, and its first row adds or removes the page you are on, so `\F` then Enter does what Logseq's `mod+shift+f` does, and the row says which of the two it will do. F stands for favorites, with Shift as in `mod+shift+f`; lower-case `\f` already opens flashcards. `:Lsg favorites toggle` and a `favorite_toggle` key, unset by default, serve a person who wants the toggle on its own key.

### The edit lives in the server and changes only what it must

Per the same rule, an action that writes a file is a server command, so `lsg.toggleFavorite` plans the edit in Rust and sends it as `workspace/applyEdit`. The SDK finds the vector and its string entries with the EDN reader that rename already uses, then inserts one literal after `[`, removes matching literals with the space beside them on their line, so a comment keeps the newline that ends it, or adds `:favorites [...]` before the map's closing `}`. Logseq writes the whole setting back through its EDN rewriter; a narrow edit keeps a person's comments and layout, and gives the same setting.

### The plugin saves `logseq/config.edn`

`lsg lsp` does not attach to `logseq/config.edn`, so Neovim loads the file into a buffer to apply the edit and leaves it unsaved. Logseq saves the setting at once, and the next `\F` reads the file, so the plugin saves the buffer when the edit lands. The server plans the edit from the file, so when that buffer has unsaved changes the plugin asks for a save first, and when another program changed the file the plugin reads it again before the edit.

### The list follows Logseq's pages, not `lsg`'s files

The sidebar looks each name up as a page, so it shows pages without a file too. `GardenIndex::favorites` keeps a name when it leads to a file, or when `lsg` already knows Logseq keeps a page for it: a name a link, tag or property value writes, a namespace parent, a property key, or a page Logseq creates in every graph. It reads the vector's string entries directly, because Logseq skips an entry that is not a string while `GardenSettings` drops the whole setting.

## Risks / Trade-offs

- [The toggle writes the page's title, while Logseq writes the name in the page's address, which is usually the same title] → both compare without regard to letter case, so either spelling toggles the same entry.
- [A favorite that names an alias toggles separately from the page's title, as in Logseq] → the picker lists the alias under its own spelling, so the person sees both entries.
