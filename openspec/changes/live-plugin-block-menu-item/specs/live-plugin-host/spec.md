## ADDED Requirements

### Requirement: A plugin's block menu items

In the live web view, the host SHALL provide `host.registerBlockContextMenuItem(label, callback)`, which adds an item named `label` to the block menu a right-click on a bullet opens, as Logseq 0.10.15's `registerBlockContextMenuItem` does ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L587)), and returns a function that removes the item. The block menu SHALL list the plugins' items after its own last item, Collapse all, in the order they were registered, as Logseq's `block-context-menu-content` draws them ([`content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L274-L281)). The selection menu SHALL NOT list them, as Logseq's doesn't. A label that is empty or not a string, or a callback that is not a function, SHALL register nothing and return a function that does nothing.

When the person chooses a plugin's item, the menu SHALL close and the host SHALL call the callback once with `{ block }`, where `block` is the name `host.block` gives the right-clicked block, in place of the `uuid` Logseq passes. An error the callback throws, or a promise it returns that rejects, SHALL be logged under the plugin's id and SHALL leave the menu and other plugins working. The host SHALL remove a plugin's items when the reader leaves the page, and when the plugin's `setup` throws.

#### Scenario: The item joins the block menu

- **WHEN** a plugin registers `Mark reviewed` and the person right-clicks a block's bullet
- **THEN** the block menu lists `Mark reviewed` after Collapse all

#### Scenario: Choosing runs the callback with the block's name

- **WHEN** the person right-clicks the bullet of `second`, chooses `Mark reviewed`, and the callback calls `host.upsertBlockProperty` with the block it receives, `reviewed` and `true`
- **THEN** the callback runs once with the name of `second`, and the Neovim buffer holds `reviewed:: true` under `second`, unsaved

#### Scenario: The selection menu has no plugin items

- **WHEN** two blocks are selected and the person right-clicks the selection
- **THEN** the selection menu doesn't list `Mark reviewed`

#### Scenario: A callback that throws

- **WHEN** a plugin's item callback throws
- **THEN** the host logs the error under the plugin's id, and the person can open the block menu again and choose another item

#### Scenario: Removing an item

- **WHEN** a plugin calls the function `registerBlockContextMenuItem` returned and the person right-clicks a bullet
- **THEN** the block menu no longer lists the item

#### Scenario: A plugin whose setup fails

- **WHEN** a plugin's `setup` registers `Half done` and then throws, and the person right-clicks a bullet
- **THEN** the block menu doesn't list `Half done`

#### Scenario: An item without a callback

- **WHEN** a plugin calls `registerBlockContextMenuItem` with an empty label, or with a label and no function
- **THEN** no item is added and the call returns a function that does nothing
