## ADDED Requirements

### Requirement: Open a link by clicking it

In a buffer the `lsg lsp` client is attached to, the plugin SHALL set the `link_click` key, `<LeftRelease>` by default, in normal mode. When the left mouse button comes up over a page link, a tag, a page-valued property or a block reference, the plugin SHALL open its target as go to definition does, so `Ctrl-o` returns to the click. A click on plain text, past the end of a line or on a block's own `id::` value, a drag, a click in insert mode and a click in a window with `'winfixbuf'` set SHALL only do what Neovim does without the plugin. `keys = { link_click = false }` SHALL leave the click unset.

#### Scenario: A click on a link opens its page

- **WHEN** the person clicks `[[Malus]]`, an alias of `Fruit/Apple`, on pages/Recipes.md
- **THEN** the window shows pages/Fruit___Apple.md, and `Ctrl-o` returns to the line of the click

#### Scenario: A click on a tag or a labelled link

- **WHEN** the person clicks `#[[multi word]]`, or `[[Fruit/Pear]]` inside `[the pear page]([[Fruit/Pear]])`
- **THEN** the window shows that page's file

#### Scenario: A click on a block reference

- **WHEN** the person clicks `((66f1a2b0-0000-4000-8000-000000000002))`
- **THEN** the window shows the page that holds the block

#### Scenario: A click elsewhere only places the cursor

- **WHEN** the person clicks plain text, or past the end of a line that ends in a link
- **THEN** the cursor moves and the window still shows pages/Recipes.md

#### Scenario: A drag that starts on a link

- **WHEN** the person presses the button on `[[Malus]]`, drags along the line and releases it
- **THEN** Neovim is in visual mode with the text selected, and the window still shows pages/Recipes.md

#### Scenario: A window with winfixbuf

- **WHEN** the window has `'winfixbuf'` set and the person clicks `[[Malus]]`
- **THEN** the cursor moves to the link, no error shows, and the window still shows pages/Recipes.md
