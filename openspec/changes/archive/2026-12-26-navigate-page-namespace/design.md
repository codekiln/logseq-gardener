## Context

Logseq 0.10.15 shows a namespaced page's place in two ways. The page title stays above the outline, and the Hierarchy section at the foot of the page lists the page's parent routes and the pages under it, with each part of each name linked to the page that part names ([`frontend/components/hierarchy.cljs` at 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/hierarchy.cljs)). A part whose page has no file still links to a page, because Logseq makes a page for every namespace parent.

`lsg` today has `\h` and `:Lsg hierarchy`, which run `lsg.namespacePages` and list every page below the current one, at any depth, in a `vim.ui.select` picker. Nothing lists the pages above. The code lens on a namespace page counts the same list. `lsg.pageNames` already answers with the namespace part of a page's title, which `\P` uses.

Three ways to keep the name in view were weighed:

- **A pinned top line (`winbar`).** Neovim draws it per window, it stays put while the buffer scrolls, and LazyVim users see one already when a plugin such as `dropbar.nvim` or `lualine`'s winbar is on. It costs one screen line.
- **A picker only.** No screen space, but the name is out of view until the reader asks.
- **A side or bottom panel with a tree.** Closest to Logseq's Hierarchy section, but it adds a window to manage, and the table in `.rulesync/rules/logseq-to-lazyvim.md` sends a panel to a split or the quickfix list, which suit lists of places rather than a tree to walk.

The top line plus the picker covers the journey in the issue with the least new UI.

## Goals / Non-Goals

**Goals:**

- A reader on a nested page always sees the page's full name and can copy it exactly.
- From any page, one key lists the parent and the pages directly under it, and a choice opens that page or, for a namespace with no file, lists its own parent and children.
- The heading outline, `\h`'s mnemonic and LazyVim's own keys keep working as they do.

**Non-Goals:**

- Clickable segments in the top line, so a mouse click on `How-To` opens `lsg/How-To`, as Logseq's links do. This change keeps the top line as text and leaves clicks for a later change once the picker is in use.
- Reaching the picker for a linked page from the link menu (`\l`). The issue suggests it; it follows once `lsg.namespace` takes a page name, and can come in the same pull request if the implementation is small.

## Decisions

### Show the name with `winbar`, on by default, scoped to garden buffers

The plugin sets the window-local `winbar` when a garden buffer enters a window and clears it when another buffer takes the window. It does not replace a `winbar` another plugin set: when the window's `winbar` is already set by someone else, `lsg` leaves it alone. The line shows the full title, with ` / ` between parts. When the window is too narrow, it drops leading parts and puts `…` in front, so the last part, the page's own name, stays readable.

A setup option `winbar = true` and a `Snacks.toggle` with id `lsg_winbar` on `<leader>uB` turn it off, following the display-switch row of the LazyVim translation table. `B` is for breadcrumb; LazyVim's `<leader>ub` switches the background, and nothing in LazyVim or snacks.nvim uses `<leader>uB`.

A journal page shows its title, such as `Dec 22nd, 2026`, with no parts.

Alternative: off by default. Rejected because the name in view is the main thing the issue asks for, and an option that is off by default is one a new reader never finds.

### Change `\h` to list the parent and the pages directly under the page

`\h` keeps its key and its mnemonic, h for hierarchy, and its picker changes. The first entry is the parent, as `↑ lsg/How-To`, when the page has one. The rest are the pages one level down, each with the count of pages under it, as `Run-a-Release  (3 under)`. The picker's prompt is the page's full name, so opening the picker also shows the name.

Choosing a page with a file opens it. Choosing a page with no file that has pages under it shows that page's picker in place, and creates nothing. Choosing a page with no file and nothing under it opens it as `\h` does today, which Logseq also allows.

The code lens on a namespace page, titled with the count of every page under it, keeps opening the full list from `lsg.namespacePages`, so its count and its list agree.

Alternative: keep `\h` listing every page below and add a second key for the parent. Rejected because one picker that walks up and down is easier to learn than two keys, and the full list is still in the code lens and the published Hierarchy section.

### Add `lsg.namespace`, which takes a page name

The picker needs a namespace with no file, which has no URI to pass, so the new command takes `{ name }` or `{ textDocument }` and answers with `{ name, parent, children }`. Each page in the answer carries `name`, `uri`, `exists` and, for children, `under`, the count of pages below it. The command reads the namespace index the code lens already uses. `lsg.namespacePages` stays, because the code lens calls it.

Names follow Logseq: the parent of `A/B/C` is `A/B`, matched without regard to letter case, and shown as the title of the page that has a file, or as written in the first reference for a page without one. An alias that is a namespaced name gives the page its place, as Logseq's `get-relation` takes the first namespaced alias.

### Copy the name with `\yp`

`\yp` and `:Lsg name` copy the page's full title to the unnamed register and to `+` when a clipboard is present, beside `\yr`, `\ye` and `\yl`, which copy a block reference, an embed and a link. y for yank and p for page.

### Page kinds

Per `.rulesync/rules/logseq-parity.md`, the picker and the top line treat each kind of page as follows. A page with a file, a page only links name, a page only tags name, and a page only a property value names all appear as children when they sit under the current page, because the namespace index already holds every logical page. A namespace parent with no file appears as the parent entry and opens its own picker. An alias places the page by its first namespaced alias. A journal has no namespace, so the top line shows its title and `\h` reports that nothing is under it. A name written in a different letter case matches its page. Pages hidden by `public:: false` or `:hidden` appear or not as the namespace index already decides for the code lens; a task checks that against the Logseq app and opens a `parity` issue if they differ. Pages Logseq makes for property keys and for built-ins such as `TODO` have no `/`, so they only appear as children of nothing.

## Risks / Trade-offs

- [The top line takes a screen line in every garden window.] → `<leader>uB` and the setup option turn it off, and the switch's state shows in which-key.
- [Another plugin's `winbar` and `lsg`'s compete.] → `lsg` sets `winbar` only when it is empty or was set by `lsg`, and a test covers both cases.
- [Changing what `\h` lists surprises a reader of an older book lesson.] → No lesson teaches `\h` yet, and codekiln has not learned `lsg`'s keys, per `.claude/rules/goals.md`.

## Open Questions

None.
