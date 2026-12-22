## ADDED Requirements

### Requirement: Open a link in a split

In a buffer the `lsg lsp` client is attached to, the plugin SHALL set the `link_split` key, `<localleader>v` by default, and `:Lsg split`. Each SHALL open the target of the page link, tag, page-valued property or block reference under the cursor, as go to definition finds it, in a new window to the right of the current one, and put the cursor in that window. A link to a page with no file SHALL open a new buffer at the path Logseq would create. `Ctrl-o` in the new window SHALL return to the link. With no link under the cursor, or when the server finds no target, no window SHALL open. The plugin SHALL also set the `link_shift_click` key, `<S-LeftMouse>` by default, which places the cursor where the click landed and does the same when the click lands on a link. The link menu SHALL offer the split with its key.

#### Scenario: The key on a page link

- **WHEN** the cursor is on `[[Malus]]`, an alias of `Fruit/Apple`, on pages/Recipes.md and the person presses `\v`
- **THEN** a window to the right shows pages/Fruit___Apple.md with the cursor in it, the first window still shows pages/Recipes.md, and `Ctrl-o` in the new window returns to pages/Recipes.md

#### Scenario: A page with no file

- **WHEN** the cursor is on `[[Fruit/Quince]]`, which has no file, and the person presses `\v`
- **THEN** a window to the right shows a new buffer for pages/Fruit___Quince.md

#### Scenario: A block reference

- **WHEN** the cursor is on `((66f1a2b0-0000-4000-8000-000000000002))` and the person runs `:Lsg split`
- **THEN** a window to the right shows the page that holds the block

#### Scenario: Plain text

- **WHEN** the cursor is on plain text and the person presses `\v`
- **THEN** no window opens

#### Scenario: A Shift-click

- **WHEN** the person Shift-clicks `#[[multi word]]`
- **THEN** a window to the right shows pages/multi word.md

#### Scenario: A Shift-click on plain text

- **WHEN** the person Shift-clicks plain text
- **THEN** the cursor moves there and no window opens
