## ADDED Requirements

### Requirement: A plugin's buttons in the header and beside the page title

In the live web view, the host passed to `setup` SHALL provide `registerUIItem(type, { key, template })` and `provideModel(model)`, as Logseq 0.10.15's `logseq.App.registerUIItem` and `logseq.provideModel` do ([LSPlugin.user.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.user.ts#L193-L204), [LSPlugin.user.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.user.ts#L590-L593)).

`registerUIItem` SHALL draw `template`, an HTML string, in an item of its own: for `type` `toolbar`, in the site header just before More, as Logseq's header draws its `:toolbar` items before its menu ([header.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/header.cljs#L258)); for `type` `pagebar`, beside the page's title, as Logseq draws its `:pagebar` items next to the title ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L480-L484)). Items of one type SHALL be ordered by key, as Logseq sorts them, and items with one key from different plugins by plugin id ([plugins.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/plugins.cljs#L1119)). A call whose key matches an item the same plugin registered SHALL replace that item, and one with an empty template SHALL remove it. A call with another type, or without a key or a string template, SHALL draw nothing. The call SHALL return a function that removes the item. The host SHALL drop `<script>` elements, `on…` attributes and `javascript:` links from the template, as Logseq's sanitizer does.

`provideModel` SHALL add the functions of `model` to the plugin's model, keeping those added earlier under other names, and SHALL return the host. When an event of a type Logseq listens for (`click`, `dblclick`, `contextmenu`, `focus`, `focusin`, `focusout`, `blur`, `keydown`, `keyup`, `keypress`, `change` or `input`) reaches an element inside an item, the host SHALL find the nearest element, from the event's target up to the item, with `data-on-<type>`, and call the model's function of that name once with `{ type, value, id, className, dataset }` of that element, plus `rect` when it has `data-rect`, as Logseq's `transformableEvent` does ([helpers.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/helpers.ts#L432-L462)). The element's `data-prevent-default="true"` SHALL prevent the event's default action. An error the function throws, a promise it returns that rejects, or a name the model lacks SHALL be logged under the plugin's id and SHALL leave the page and other plugins working.

The items SHALL stay when the page changes, including when the view redraws the whole page. The items beside the title SHALL hide while the view is zoomed into a block, as Logseq draws no page head for a block. The host SHALL remove a plugin's items when the reader leaves the page and when the plugin's `setup` throws. A published site's host SHALL NOT provide either call. The host's `apiVersion` SHALL stay `1`.

This decides no page `lsg` knows, so the page cases of Logseq parity don't apply: the items act on the page the view already shows.

#### Scenario: A button in the header

- **WHEN** a plugin calls `host.registerUIItem('toolbar', { key: 'review', template: '<a data-on-click="openReview">Review</a>' })` and `host.provideModel({ openReview })`, and the person clicks Review
- **THEN** Review shows in the header just before More, and `openReview` runs once with an event whose `type` is `click` and whose `dataset` holds `onClick: 'openReview'`

#### Scenario: A button beside the page title

- **WHEN** a plugin registers a `pagebar` item on the page `Fruit`
- **THEN** the item shows beside the title `Fruit`, and a right-click on the item doesn't open the page menu

#### Scenario: Items ordered by key

- **WHEN** one plugin registers the toolbar key `zeta` and another then registers `alpha`
- **THEN** the header shows `alpha` before `zeta`

#### Scenario: Same key replaces

- **WHEN** a plugin registers the key `review` twice with different templates
- **THEN** the header shows one item, with the second template

#### Scenario: Two plugins with one key

- **WHEN** two plugins each register the toolbar key `review`
- **THEN** both items show, ordered by plugin id, because a key names an item within its own plugin only

#### Scenario: Empty template removes

- **WHEN** a plugin registers the key `review` and then registers it again with the template `''`
- **THEN** the header shows no item for `review`

#### Scenario: Removing an item

- **WHEN** a plugin calls the function `registerUIItem` returned
- **THEN** the item no longer shows

#### Scenario: Scripts and handlers dropped

- **WHEN** a template holds a `<script>` element and an `onclick` attribute
- **THEN** the item shows the rest of the template without them, and neither runs

#### Scenario: A missing model function

- **WHEN** the person clicks an element whose `data-on-click` names a function the plugin's model lacks, or one that throws
- **THEN** the host logs the problem under the plugin's id, and the person can click the plugin's other buttons

#### Scenario: Prevent the default action

- **WHEN** the person clicks a link in an item that carries `data-on-click` and `data-prevent-default="true"`
- **THEN** the model's function runs and the browser doesn't follow the link

#### Scenario: Items stay across a change from Neovim

- **WHEN** a plugin registers a toolbar and a pagebar item and the person changes the page in Neovim, including a change that redraws the whole page
- **THEN** both items still show, once each

#### Scenario: No pagebar items while zoomed

- **WHEN** the view is zoomed into a block
- **THEN** the pagebar items are hidden and the toolbar items still show

#### Scenario: Setup fails after registering an item

- **WHEN** a plugin's `setup` registers an item and then throws
- **THEN** the item doesn't show, the host logs the error, and other plugins' items stay

#### Scenario: Published host offers neither call

- **WHEN** a plugin's `setup` runs on a published page
- **THEN** `host.registerUIItem` and `host.provideModel` are undefined
