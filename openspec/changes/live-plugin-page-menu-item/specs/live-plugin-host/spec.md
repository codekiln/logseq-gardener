## ADDED Requirements

### Requirement: A plugin's page menu items

In the live web view, the host SHALL provide `host.registerPageMenuItem(label, callback)`, which adds an item named `label` to the page items in More, as Logseq 0.10.15's `registerPageMenuItem` adds one to the page menu ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L492-L495)), and returns a function that removes the item. More SHALL list the plugins' items right after Make public or Make private, its last page item, in the order they were registered, as Logseq's `page-menu` lists them after its own items ([`page_menu.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page_menu.cljs#L162-L166)). The plugins' items SHALL show exactly when More's page items show, so they are absent while the view is zoomed into a block. A label that is empty or not a string, or a callback that is not a function, SHALL register nothing and return a function that does nothing.

When the person chooses a plugin's item, More SHALL close and the host SHALL call the callback once with `{ page }`, where `page` is the title of the page the view shows in lower case, as Logseq passes the page's name. An error the callback throws, or a promise it returns that rejects, SHALL be logged under the plugin's id and SHALL leave More and other plugins working. The host SHALL remove a plugin's items when the reader leaves the page, and when the plugin's `setup` throws.

This decides no page `lsg` knows, so the page cases of Logseq parity don't apply: the items act on the page the view already shows.

#### Scenario: The item joins the page items

- **WHEN** a plugin registers `Count words` and the person opens More on `Fruit`
- **THEN** More lists `Count words` right after Make public

#### Scenario: Choosing runs the callback with the page's name

- **WHEN** the person chooses `Count words` on `Fruit`, and the callback reads the page with `host.getPage` and sets a property on its first block with `host.upsertBlockProperty`
- **THEN** More closes, the callback runs once with `{ page: 'fruit' }`, `host.getPage` answers with the page `Fruit`, and the Neovim buffer holds the property, unsaved

#### Scenario: No plugin items while zoomed

- **WHEN** the view is zoomed into a block of `Fruit` and the person opens More
- **THEN** More doesn't list `Count words`

#### Scenario: A callback that throws

- **WHEN** a plugin's page menu item callback throws
- **THEN** the host logs the error under the plugin's id, and the person can open More again and choose another item

#### Scenario: Removing an item

- **WHEN** a plugin calls the function `registerPageMenuItem` returned and the person opens More
- **THEN** More no longer lists the item

#### Scenario: A plugin whose setup fails

- **WHEN** a plugin's `setup` registers `Half done` with `registerPageMenuItem` and then throws, and the person opens More
- **THEN** More doesn't list `Half done`

#### Scenario: An item without a callback

- **WHEN** a plugin calls `registerPageMenuItem` with an empty label, or with a label and no function
- **THEN** no item is added and the call returns a function that does nothing
