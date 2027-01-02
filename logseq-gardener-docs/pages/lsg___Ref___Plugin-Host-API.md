tags:: [[Diataxis/Reference]]
see-also:: [[lsg/How-To/Add-a-Site-Plugin]], [[lsg/Ref/Build-Plugin-Protocol]], [[lsg/Ref/First-Party-Plugins]], [[lsg/Ref/Host-Integration-API]]

- # Plugin Host API Reference
	- ## Overview
		- A site plugin adds browser behaviour to a published site, such as a recording player that keeps playing while the reader moves between pages. Each plugin has a JSON manifest, which `lsg publish --plugin PATH` reads, and a browser module, which the plugin host imports into published pages. The host API version is `1`.
		- This page describes the manifest, the data each page carries for plugins, the `host` object a module receives, and the navigation the host performs. [[lsg/Ref/Build-Plugin-Protocol]] describes the `build` section, which adds content to pages at build time. [[lsg/How-To/Add-a-Site-Plugin]] shows a complete manifest and module.
		- Rust callers set `SiteOptions::plugins` to the manifest paths.
		- The plugins that ship inside `lsg` use this same API and share one id namespace with manifests; a garden turns them on with `:lsg/plugins` in `logseq/config.edn`, as [[lsg/Ref/First-Party-Plugins]] describes.
	- ## Manifest
		- | Field | Meaning |
		  | --- | --- |
		  | `id` | Lower-case letters, digits and single hyphens; unique in the build. The plugin's files go to `plugins/<id>/`. |
		  | `apiVersion` | The host API version. This build supports `1`. |
		  | `version` | The plugin's own version, copied to `lsg-site.json`. |
		  | `module` | An ES module (`.js` or `.mjs`), relative to the manifest's folder. Optional with `build`. |
		  | `styles` | Optional stylesheets (`.css`), relative to the manifest's folder. The host adds each once. Needs `module`. |
		  | `activation` | `after-load` imports the module on every page; `on-demand` imports it on the first page whose metadata has an entry for the plugin. Present exactly when `module` is. |
		  | `pageProperties` | Optional page property names the plugin reads. |
		  | `build` | Optional command that runs once per build, as [[lsg/Ref/Build-Plugin-Protocol]] describes. |
		- ### Manifest checks
			- The build checks every manifest before it creates the output directory, and stops with the manifest's path and the problem when:
				- a field is missing, unknown or malformed;
				- `apiVersion` is unsupported;
				- two manifests share an `id`;
				- a manifest has neither `module` nor `build`;
				- a module, stylesheet or build program path is absolute, contains `..`, passes through a symlink or is not a regular file;
				- a stylesheet name collides with the module or another stylesheet of the plugin, ignoring letter case.
			- Plugins are ordered by `id`, so the order of `--plugin` arguments does not change the output.
			- The SDK's `plugins::read_manifests` runs the same checks for other callers.
			- [`tests/fixtures/plugins/recorder`](https://github.com/codekiln/logseq-gardener/tree/main/tests/fixtures/plugins/recorder) is a complete example.
		- Each plugin with a browser module is listed under `plugins` in [[lsg/Ref/Site-Manifest]].
	- ## What a page carries
		- With at least one plugin that has a `module`, from `--plugin` or from the garden's `:lsg/plugins` key, every page except the graph view gets two elements before the end of its head:
			- A `<script type="application/json" data-lsg-page>` element with the page's `id`, `title` and `url`, the site `revision`, and `plugins`. For each plugin, `plugins` holds the values of its `pageProperties` that the page shows readers, as authored text, and the values its build command contributed for the page.
			- A module script that imports `lsg-host-<digest>.mjs` after first paint.
		- A property hidden by `:block-hidden-properties`, a page without page properties turned on (`:publishing/page-properties?`) and a withheld page give the plugin nothing. A page with none of a plugin's properties or contributions has no entry for it.
		- Without plugins, or with only build-time plugins, pages carry neither element and request no host or plugin code.
		- In the live web view, which [[lsg/How-To/See-a-Page-Live-in-a-Browser]] shows, the page metadata also has `live`, the address of the host's live module, and the `revision` is `live`.
	- ## Module
		- The module's default export is `{ id, apiVersion: 1, setup(host) }`, with `id` matching the manifest.
		- The host checks the export, then calls `setup` once per document. `setup` may return a cleanup function.
		- A mismatched export or a failing import is logged to the console and skipped, and the page keeps working.
		- If `setup` throws, the host removes that plugin's regions, provided styles and listeners and logs the error, and the other plugins keep working.
		- When the page unloads, the host aborts the page signal, calls every cleanup function once and removes the plugins' regions and provided styles.
	- ## The host object
		- | Member | Description |
		  | --- | --- |
		  | `apiVersion` | `1`. |
		  | `document` | The document. |
		  | `baseURL` | The site root. |
		  | `onPageAdopted(listener)` | Calls `listener` now for the current page and after every later navigation. Returns a function that removes the listener. |
		  | `onPageChanged(listener)` | Calls `listener` after the live web view changes blocks of the open page. On a published site it never calls `listener`. Returns a function that removes the listener. |
		  | `block(element)` | The name of the block that holds `element`, or `null`. |
		  | `onMacroRendererSlotted(listener)` | Calls `listener` for each `{{renderer …}}` slot on the page, now and after every later navigation, and in the live web view for the slots of each block that changes, as Logseq's `onMacroRendererSlotted` does. Returns a function that removes the listener. |
		  | `provideStyle(style)` | Only in the live web view: adds CSS to the page, as Logseq's `provideStyle` does. `style` is a CSS string or `{ key, style }`. Returns the host. A published site has no `provideStyle`. |
		  | `edit({ block, content })` | Only in the live web view: asks Neovim to replace a block's text. A published site has no `edit`, so check `if (host.edit)` before you offer an edit. |
		  | `text(block)` | Only in the live web view: reads a block's own text from the Neovim buffer, in the form `edit` takes. A published site has no `text`. |
		  | `insert({ block, content, sibling, before })` | Only in the live web view: asks Neovim to add a block next to or under a block, as Logseq's `insertBlock` does. A published site has no `insert`. |
		  | `remove({ block })` | Only in the live web view: asks Neovim to remove a block with its children, as Logseq's `removeBlock` does. A published site has no `remove`. |
		  | `moveBlock(src, target, options)` | Only in the live web view: asks Neovim to move a block with its children, as Logseq's `moveBlock` does. A published site has no `moveBlock`. |
		  | `insertBatch(block, batch, options)` | Only in the live web view: asks Neovim to add a tree of blocks in one edit, as Logseq's `insertBatchBlock` does. A published site has no `insertBatch`. |
		  | `setBlockCollapsed(block, flag)` | Only in the live web view: asks Neovim to fold or open a block, as Logseq's `setBlockCollapsed` does. A published site has no `setBlockCollapsed`. |
		  | `insertAtEditingCursor(text)` | Only in the live web view: types `text` at the caret of the block editor, as Logseq's `insertAtEditingCursor` does. A published site has no `insertAtEditingCursor`. |
		  | `getEditingCursorPosition()` | Only in the live web view: where the block editor's caret is, in its text and on screen, as Logseq's `getEditingCursorPosition` does. A published site has no `getEditingCursorPosition`. |
		  | `getEditingBlockContent()` | Only in the live web view: the block editor's text, unsaved typing included, as Logseq's `getEditingBlockContent` does. A published site has no `getEditingBlockContent`. |
		  | `getPage(name)` | Only in the live web view: reads another page of the garden, as Logseq's `getPage` does. A published site has no `getPage`. |
		  | `getPageBlocksTree(name)` | Only in the live web view: reads a page's blocks as a tree, as Logseq's `getPageBlocksTree` does. A published site has no `getPageBlocksTree`. |
		  | `getBlock(block, { includeChildren })` | Only in the live web view: reads a block anywhere in the garden by its uuid, as Logseq's `getBlock` does. A published site has no `getBlock`. |
		  | `getBlockProperties(block)` | Only in the live web view: reads a block's properties by its uuid, as Logseq's `getBlockProperties` does. A published site has no `getBlockProperties`. |
		  | `getPreviousSiblingBlock(block)`, `getNextSiblingBlock(block)` | Only in the live web view: reads the block before or after a block at the same level, as Logseq's calls of the same names do. A published site has neither. |
		  | `getUserConfigs()` | Only in the live web view: the garden's settings, such as its date format and its `TODO` or `LATER`, as Logseq's `getUserConfigs` answers them. A published site has no `getUserConfigs`. |
		  | `getCurrentGraph()` | Only in the live web view: the graph's address, its folder's name and its folder, as Logseq's `getCurrentGraph` answers them. A published site has no `getCurrentGraph`. |
		  | `getPagesFromNamespace(ns)` | Only in the live web view: lists every page below a namespace, as Logseq's `getPagesFromNamespace` does. A published site has no `getPagesFromNamespace`. |
		  | `getPagesTreeFromNamespace(ns)` | Only in the live web view: lists the pages below a namespace as a tree, as Logseq's `getPagesTreeFromNamespace` does. A published site has no `getPagesTreeFromNamespace`. |
		  | `createPage(name, properties, options)` | Only in the live web view: makes a page, as Logseq's `createPage` does, and opens it unless `options.redirect` is `false`. A published site has no `createPage`. |
		  | `renamePage(oldName, newName)` | Only in the live web view: asks Neovim to rename a page and every link to it, as Logseq's `renamePage` does. A published site has no `renamePage`. |
		  | `openPage(name, { anchor, replace })` | Only in the live web view: goes to a page, as Logseq's `pushState('page', { name })` does. A published site has no `openPage`. |
		  | `pushState(route, params, query)`, `replaceState(route, params, query)` | Only in the live web view: Logseq's own arguments for `openPage`; only the `page` route goes. A published site has neither. |
		  | `openInSidebar(target)` | Only in the live web view: opens a page or a block in the right sidebar, as Logseq's `openInRightSidebar` does. A published site has no `openInSidebar`. |
		  | `currentPage()` | Only in the live web view: the page the view shows, or the block it is zoomed into, as Logseq's `getCurrentPage` does. A published site has no `currentPage`. |
		  | `currentBlock()` | Only in the live web view: the block you are editing, or the first selected block, as Logseq's `getCurrentBlock` does. A published site has no `currentBlock`. |
		  | `selectedBlocks()` | Only in the live web view: the blocks you selected, as Logseq's `getSelectedBlocks` does. A published site has no `selectedBlocks`. |
		  | `getBlockProperty(block, key)` | Only in the live web view: reads one property of a block, as Logseq's `getBlockProperty` does. A published site has no `getBlockProperty`. |
		  | `upsertBlockProperty(block, key, value)` | Only in the live web view: asks Neovim to set one property of a block, as Logseq's `upsertBlockProperty` does. A published site has no `upsertBlockProperty`. |
		  | `removeBlockProperty(block, key)` | Only in the live web view: asks Neovim to remove one property of a block, as Logseq's `removeBlockProperty` does. A published site has no `removeBlockProperty`. |
		  | `registerSlashCommand(label, callback)` | Only in the live web view: adds a command to the block editor's `/` menu, as Logseq's `registerSlashCommand` does. Returns a function that removes the command. A published site has no `registerSlashCommand`. |
		  | `registerCommandPalette({ key, label, keybinding }, callback)` | Only in the live web view: adds a command to the command palette, optionally with a key, as Logseq's `registerCommandPalette` does. Returns a function that removes the command. A published site has no `registerCommandPalette`. |
		  | `registerCommandShortcut(keybinding, callback, opts)` | Only in the live web view: binds a key to `callback` without adding a command to the command palette, as Logseq's `registerCommandShortcut` does. Returns a function that removes the key. A published site has no `registerCommandShortcut`. |
		  | `registerBlockContextMenuItem(label, callback)` | Only in the live web view: adds an item to the menu a right-click on a block's bullet opens, as Logseq's `registerBlockContextMenuItem` does. Returns a function that removes the item. A published site has no `registerBlockContextMenuItem`. |
		  | `registerPageMenuItem(label, callback)` | Only in the live web view: adds an item to the page items in More, as Logseq's `registerPageMenuItem` adds one to the page menu. Returns a function that removes the item. A published site has no `registerPageMenuItem`. |
		  | `registerUIItem(type, { key, template })` | Only in the live web view: draws a button from an HTML template in the header, for `toolbar`, or beside the page title, for `pagebar`, as Logseq's `registerUIItem` does. Returns a function that removes the item. A published site has no `registerUIItem`. |
		  | `provideModel(model)` | Only in the live web view: adds the functions that a `registerUIItem` template's `data-on-click` and other `data-on-<event>` attributes call, as Logseq's `provideModel` does. Returns the host. A published site has no `provideModel`. |
		  | `showMsg(content, status, { key, timeout })` | Only in the live web view: shows `content` in a notice at the top right, as Logseq's `logseq.UI.showMsg` does. Returns a promise of the notice's key. A published site has no `showMsg`. |
		  | `closeMsg(key)` | Only in the live web view: closes the notice with that key, as Logseq's `logseq.UI.closeMsg` does. A published site has no `closeMsg`. |
		  | `settings` | Only in the live web view: the plugin's settings, read from `~/.logseq/settings/<plugin id>.json` before `setup` runs, as Logseq's `logseq.settings` is. A published site has no `settings`. |
		  | `useSettingsSchema(schema)` | Only in the live web view: fills the keys your settings lack with the schema's defaults and saves them, as Logseq's `useSettingsSchema` does. Returns the host. A published site has no `useSettingsSchema`. |
		  | `updateSettings(attrs)` | Only in the live web view: merges `attrs` into your settings and saves them to the file, as Logseq's `updateSettings` does. A published site has no `updateSettings`. |
		  | `onSettingsChanged(listener)` | Only in the live web view: calls `listener(settings, previous)` after your settings change, in the browser or in the file, as Logseq's `onSettingsChanged` does. Returns a function that removes the listener. A published site has no `onSettingsChanged`. |
		  | `showSettingsUI()` | Only in the live web view: opens your plugin's settings form, as Logseq's `showSettingsUI` opens its plugin settings panel. A published site has no `showSettingsUI`. |
		  | `hideSettingsUI()` | Only in the live web view: closes your plugin's settings form, as Logseq's `hideSettingsUI` does. A published site has no `hideSettingsUI`. |
		  | `persistentRegion(localId)` | Returns `{ element, dispose }`. `element` is a `<div data-lsg-plugin="<id>" data-lsg-region="<localId>">` at the end of the body, outside `<main>`, kept across navigations. |
		- A plugin that must also run on an older `lsg` checks that a member exists before it calls it. New members keep the API version at `1`. Logseq does the same: it adds hooks without changing its API version and notes each one with `@added`.
		- ### onPageAdopted
			- The listener receives `{ page: { id, title, url }, main, revision, metadata, signal }`:
				- `page` names the adopted page, and `main` is its `<main>` element.
				- `revision` is the site revision.
				- `metadata` is this plugin's entry from the page metadata, or `{}`.
				- `signal` is aborted before the page is replaced. Pass it to `addEventListener` for listeners that belong to one page. Each plugin has its own signal.
		- ### block
			- A block's name is `{ uuid, line, version }`:
				- `uuid` is the block's `id::` value, or `null` when the block has none. It is Logseq's name for a block.
				- `line` is the number of the block's first line in the page's file, counted from 1 as Neovim shows it, and `version` is the page version that line belongs to. The live web view counts page versions itself, adding one for each change any editor sharing the server makes to the page.
			- On a published site `line` and `version` are `null`, and `block` returns `null` for a block without an `id::`.
			- An element inside an embedded block or a block reference belongs to the block that shows the embed or the reference. An element outside every block, such as the page title, gives `null`.
			- A name with a `uuid` stays good across changes. A name without one stays good while the block's own text stays the same: the live view's server moves it past lines added or removed elsewhere on the page, as Logseq's uuids survive edits, and a change to the block's children leaves it good. It settles as `stale` once the block's own text changes, when another editor sharing the server draws the page, when Neovim closes the page, and after many later changes; read the new name from the change event or from `block`. `remove` doesn't follow a name: it takes the block's children too, so a name from an older version settles as `stale` there. `moveBlock` follows both of its names, and `insertBatch` follows its name as `insert` does.
		- ### onMacroRendererSlotted
			- A block that writes `{{renderer :kanban, todo}}` asks for a plugin's view in its place, as in Logseq 0.10.15, whose [`logseq.App.onMacroRendererSlotted`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L520-L545) hands each plugin the macro's slot. `lsg` draws the macro as an empty `<span class="lsg-renderer">`, whose `data-lsg-renderer` holds the arguments as a JSON list. Inside a block reference's link or a breadcrumb it draws nothing.
			- The listener receives `{ element, arguments, block, page, signal }`:
				- `element` is the slot. Draw your view into it. It is a `<span>` inside the block's text, so set `display: block` on it, or add your own element to it, for a view that takes its own lines.
				- `arguments` holds the macro's arguments, trimmed, the renderer's name first, such as `[":kanban", "todo"]`. Draw only for your own renderer's name. A module can't name a variable `arguments`, so rename it when you unpack it, as in `({ element, arguments: args }) => …`.
				- `block` names the block that holds the slot, as `block(element)` does: in an embed, the block that shows the embed. `block(element)` on any element you draw into the slot names the same block.
				- `page` is `{ id, title, url }`.
				- `signal` aborts when the slot goes away: when the reader leaves the page, and in the live web view also when the slot's block changes again or is removed.
			- The host calls the listener once for each slot already on the page when you register it, and after each navigation for the new page's slots, after your `onPageAdopted` listeners. A slot that no plugin fills stays empty and takes no space. Lists you draw in a slot keep the browser's own list styles, not the outline's bullets, and your stylesheet can style them.
			- In the live web view, a change to a block draws its slot again, empty, and the host calls the listener for the new slot, with a `signal` that aborts when the block's `onPageChanged` signal does, before it calls `onPageChanged` listeners. A slot in a child block belongs to the child. A click inside a slot doesn't open the block editor, so your view can take clicks, as Logseq keeps a slot's clicks from its block.
			- Logseq passes a slot id for `logseq.provideUI` and the block's `uuid`. `lsg` passes the element itself, so you draw into it directly, and the block's name, whose `uuid` holds the `id::` when the block has one.
		- ### provideStyle
			- `host.provideStyle(style)` adds your CSS to the page in a `<style>` element of your plugin's own, as Logseq 0.10.15's [`provideStyle`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.core.ts#L289-L306) does, in the live web view. Use it for a style you build or change while the page is open; a fixed stylesheet can go in the manifest's `styles` instead, which works on a published site too. A published site has no `provideStyle`, so call it as `host.provideStyle?.(…)` in a plugin that also runs there.
			- This plugin shows finished tasks without a line through:
				- ```js
				  export default { id: 'plain-done', apiVersion: 1, setup(host) {
				    host.provideStyle?.('.done { text-decoration: none; }');
				  } };
				  ```
			- `style` is a CSS string, or `{ key, style }`. A later call with the same `key` replaces that style, so pass a key for a style you change, such as one that follows a setting. A key names a style within your plugin only, so two plugins can use the same key. Each call without a key adds another element. A style that is empty or only spaces adds nothing.
			- `provideStyle` returns the host, so calls chain: `host.provideStyle(a).provideStyle({ key: 'k', style: b })`.
			- The host puts your styles after `lsg`'s own stylesheet and just before the garden's `logseq/custom.css`, so anything `custom.css` can restyle, your plugin can too, and when the two set the same property with equally specific selectors, the person's `custom.css` wins. Logseq 0.10.15 gives the same result when it starts, because it adds `custom.css` after it loads plugins ([handler.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler.cljs#L79-L86)). To win over `custom.css`, use a more specific selector. In the live web view, a `custom.css` the person creates while the page is open comes before your styles until the page reloads. The manifest's `styles` load at the end of the head, after `custom.css`.
			- Your styles stay while the page changes. The host removes them when it removes your plugin: when `setup` throws and when the page unloads.
			- Each element carries `data-lsg-plugin-style` with your plugin's id, and `data-lsg-style-key` with the key when the call has one, so you can find your styles in the browser's inspector.
		- ### onPageChanged
			- The listener receives `{ page: { id, title, url }, main, version, blocks }`. `version` is the page's new version, and each entry in `blocks` is `{ block, change, element, signal }`:
				- `block` is the block's name. For a removed block, it is the name in the version before the change.
				- `change` is `added`, `changed` or `removed`.
				- `element` is the block's new `<li>`, or `null` for a removed block.
				- `signal` aborts when the block changes again, when it is removed, and before the reader leaves the page. Pass it to timers and listeners that belong to the block's content.
			- A change to a block's own text redraws the block with the blocks under it, so those come as `changed` too, with new elements and new signals.
			- The event is about the open page only, unlike Logseq's `logseq.DB.onChanged`, which covers the whole graph.
		- ### edit
			- `content` is the block's own text without its bullet or indentation: its continuation lines and property lines, without its children. Keep the `id::` line in `content` to keep the block's id.
			- `edit` returns a promise that settles with `{ landed: true, block }`, where `block` is the block's new name, or `{ landed: false, reason }`:
				- `stale`, when one of these happened:
					- The name has no `uuid`, and since its version someone changed the block's own text, or another editor sharing the server drew the page. Nothing was sent.
					- Neovim's next change does not hold the new text, because Neovim dropped the edit or the person typed in the block first.
					- Neovim no longer has the page open.
				- `refused`: Neovim refused the edit.
				- `timeout`: Neovim sent no change within 2 seconds.
			- To change part of a block, read its text with `text` first and pass the name `text` returns.
			- Neovim can answer `applied: true` to an edit it then drops, so the host settles the promise from Neovim's next change instead. The edit leaves the buffer unsaved, as typing does.
		- ### text
			- `text(block)` returns a promise that settles with `{ found: true, content, block }` or `{ found: false, reason }`:
				- `content` is the block's own text as the Neovim buffer holds it, unsaved changes included: the text `edit` replaces, without the bullet or indentation, with continuation lines and property lines, and without children.
				- `block` is `{ uuid: null, line, version }`: the block's line in the version the text came from, without its `uuid` even when the block has an `id::`. Pass it to `edit`. If anyone changed the block's own text after the read, the edit settles as `stale` instead of overwriting their typing, and you read again. Changes elsewhere on the page leave the name good.
				- `reason` is one of these:
					- `stale`: the name is out of date, as for `edit`, the block isn't on the page, the line holds no block, or Neovim no longer has the page open.
					- `refused`: the live view's server refused the request or didn't answer.
			- Logseq 0.10.15's [`logseq.Editor.getBlock`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api/block.cljs#L11-L28) returns a whole block entity, whose `content` is the text [`updateBlock`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L676-L684) replaces. `text` returns only that text, under the same name, `content`. To read a child, call `text` with the child's name.
		- ### insert
			- `insert` adds a block that holds `content`, in the form `edit` takes, where Logseq 0.10.15's [`insertBlock`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L603-L646) puts it. `sibling` and `before` are `false` when you leave them out:
				- | `sibling` | `before` | The new block goes |
				  | --- | --- | --- |
				  | `false` | `false` | after the block's children, as its last child |
				  | `false` | `true` | before the block's children, as its first child |
				  | `true` | `false` | after the block and its children, as its next sibling |
				  | `true` | `true` | right before the block, as its previous sibling |
			- A child takes the indentation of the block's other children, or one tab more than the block when it has none. The block keeps its text, its properties and its fold, so a child added under a collapsed block stays hidden until you expand it.
			- `insert` settles as `edit` does, and with `{ landed: true, block }` it names the new block, so you can insert under it or edit it next. `block.uuid` is the `id::` value when `content` has an `id::` line, and `null` otherwise.
			- Logseq's `insertBlock` also takes `properties`, `customUUID` and `focus`, and a page name in place of a block. `insert` takes none of these: write property lines, `id::` included, into `content`, and name a block on the page.
		- ### insertBatch
			- `insertBatch(block, batch, { sibling, before, keepUUID })` adds a tree of blocks next to or under the block `block` names, where Logseq 0.10.15's [`insertBatchBlock`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L649-L665) puts it. `block` is a block's name, or its `uuid` as a string. `batch` is one block or a list of blocks, each `{ content, properties, children }`, where `children` is a list of blocks of the same shape:
				- | Options | The tree goes |
				  | --- | --- |
				  | `sibling: true` | after the block and its children, at its level |
				  | `sibling: true, before: true` | after the block before this one: right before the block when a sibling is above it, after its parent and the parent's children when it is a first child, and at the top of the page for the page's first block |
				  | `sibling: false` | before the block's children, as its first children |
				  | no `sibling` | as the block's first children when it has children, and after the block when it has none |
			- `before` without `sibling` changes nothing, as in Logseq. Leaving `sibling` out differs from `sibling: false`, as it does in Logseq.
			- The whole tree is one edit of the Neovim buffer, so one `u` in Neovim takes all of it out. The buffer stays unsaved.
			- Each block's `properties` become property lines under its first line, written as `upsertBlockProperty` writes one. A key goes in lower case, and a list value becomes page references joined by `, `, so `{ tags: ['book', 'later'] }` writes `tags:: [[book]], [[later]]`. A space in a key becomes `-`, so `Due Date` writes `due-date::`; Logseq writes `due date::`, which it then doesn't read as a property.
			- Without `keepUUID`, no block keeps an `id`, from `properties` or from an `id::` line in `content`, as Logseq drops it. With `keepUUID: true`, each `id` stays. The call changes nothing and settles with `{ landed: false, reason: 'refused' }` when an `id` isn't a UUID, when a block on the page already has it, or when the batch holds it twice. Logseq checks every page of the graph; the live web view checks the page it shows.
			- `insertBatch` settles as `insert` does, and with `{ landed: true, blocks }` it names each new top-level block, with its `uuid` when `keepUUID` kept its `id`. A batch with no block, or a block whose `content` isn't a string, settles with `{ landed: false, reason: 'refused' }`.
			- A line in `content` that starts with `- ` becomes a child of the block, as it does with `insert`. Logseq keeps only the block's first line then.
- Logseq copies a numbered list's numbering onto the new blocks; `insertBatch` doesn't yet.
			- ```js
			  host.registerSlashCommand?.('Add a reading list', async ({ block }) => {
			    await host.insertBatch(block, [
			      { content: 'Books', children: [{ content: 'The Pragmatic Programmer', properties: { status: 'to read' } }] },
			      { content: 'Articles' },
			    ], { sibling: false });
			  });
			  ```
		- ### remove
			- `remove` removes the block with all its children, as Logseq 0.10.15's [`removeBlock`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L668-L673) does. It settles with `{ landed: true }` when Neovim's next change shows the removal, and with `{ landed: false, reason }` as `edit` does.
		- ### moveBlock
			- `moveBlock(src, target, { before, children })` moves the block `src` names, with all its children, where Logseq 0.10.15's [`moveBlock`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L686-L700) puts it. `src` and `target` are each a block's name, or its `uuid` as a string:
				- | Option | The block goes |
				  | --- | --- |
				  | `before: true` | right before the target, at its level |
				  | `children: true` | before the target's children, as its first child |
				  | neither | after the target and its children, at its level |
			- The move is one edit of the Neovim buffer, the same edit a drag of a block's bullet makes, so one `u` in Neovim puts the block and its children back.
			- `moveBlock` settles as `edit` does, and with `{ landed: true, block }` it names the moved block at its new line. It follows both names past changes elsewhere on the page.
			- When the target is the block or inside it, nothing moves and the call still settles with `landed: true`, as Logseq does nothing then.
			- `moveBlock` moves blocks only within the page the live web view shows. A `uuid` of a block on another page moves nothing, settles with `{ landed: false, reason: 'refused' }` and logs a warning with your plugin's id in the browser's console.
			- ```js
			  host.registerPageMenuItem?.('Move the first block to the end', async ({ page }) => {
			    // A page's properties come first as a block of their own, which doesn't move.
			    const blocks = ((await host.getPageBlocksTree(page)) ?? []).filter((block) => !block['preBlock?']);
			    if (blocks.length > 1) await host.moveBlock(blocks[0].block, blocks.at(-1).block);
			  });
			  ```
		- ### setBlockCollapsed
			- `setBlockCollapsed(block, flag)` folds or opens a block, as Logseq 0.10.15's [`setBlockCollapsed`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L728-L739) does. `block` is a block's name, or its `uuid` as a string. `flag` is what Logseq takes:
				- | `flag` | The block |
				  | --- | --- |
				  | `true`, or `{ flag: true }` | folds |
				  | `false`, or `{ flag: false }` | opens |
				  | `'toggle'`, or `{ flag: 'toggle' }` | opens when its text holds `collapsed:: true`, and folds otherwise |
			- As in Logseq, any other value that JavaScript reads as true folds the block, and a missing `flag` opens it.
			- The call makes the same change as a click on the block's arrow: Neovim's buffer gains `collapsed:: true` after the block's properties, or loses its `collapsed::` line, and stays unsaved. The block folds in the browser once the change arrives.
			- `setBlockCollapsed` settles as `edit` does, and with `{ landed: true, block }` it names the block in the version that holds the fold. A block that already has the fold settles with `landed: true` and changes nothing.
			- A block without children stays open and the call still settles with `landed: true`, as Logseq folds only a block with children. Logseq also folds a query block without children; `lsg` doesn't yet, the same as for the arrow.
			- ```js
			  host.registerPageMenuItem?.('Fold every finished task', async ({ page }) => {
			    for (const block of (await host.getPageBlocksTree(page)) ?? []) {
			      if (/^DONE /.test(block.content)) await host.setBlockCollapsed(block.block, true);
			    }
			  });
			  ```
		- ### Typing at the caret
			- `insertAtEditingCursor(text)`, `getEditingCursorPosition()` and `getEditingBlockContent()` act on the block editor you have open, as Logseq 0.10.15's [calls of the same names](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L505-L526) do. Call them from a `/` command, a palette command or a key bound with `keybinding.mode: 'editing'`: each of these runs with the editor open.
				- ```js
				  host.registerCommandPalette?.({ key: 'time', label: 'Insert the time', keybinding: { mode: 'editing', binding: 'mod+shift+e' } }, async () => {
				    const time = new Date().toTimeString().slice(0, 5);
				    await host.insertAtEditingCursor(time);
				  });
				  ```
			- `insertAtEditingCursor(text)` puts `text` at the caret and leaves the caret after it, so you keep typing. With text selected, the text goes in before the selection, which stays, as in Logseq. The text goes in as a paste does: `Mod+Z` takes it back, with anything you typed after it, as it takes back your typing, and it reaches Neovim with the rest of the block when you leave the block. It settles with `true` when the editor took the text, and with `false` when no editor is open, the editor is saving, or `text` isn't a string. Logseq's settles with nothing.
			- `getEditingCursorPosition()` settles with `{ pos, left, top, rect }`, as Logseq's does. `pos` is the caret's place in the editor's text. `left` and `top` are where the caret is drawn, in pixels from the editor's top-left corner to the top of the caret's line. `rect` is the editor's box in the window, with `left`, `top`, `width`, `height` and the rest of a `DOMRect`, so `rect.left + left` and `rect.top + top` place a popup at the caret.
			- `getEditingBlockContent()` settles with the editor's text as it stands, before it is saved.
			- With no editor open, the calls change nothing, and the two reads settle with `null`. A callback that awaits something slow before it types finds whichever editor is open by then, as in Logseq.
		- ### Block properties
			- `getBlockProperty(block, key)`, `upsertBlockProperty(block, key, value)` and `removeBlockProperty(block, key)` take the arguments Logseq 0.10.15's [calls of the same names](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L784-L792) take. `block` is a block's name, or its `uuid` as a string:
				- ```js
				  host.registerSlashCommand?.('Mark done', async ({ block }) => {
				    await host.upsertBlockProperty(block, 'status', 'done');
				  });
				  ```
			- A block's properties are the `key:: value` lines right after its first line. When the first line is itself a property, or opens a code fence, a quote or a table, the properties start on the first line, as in Logseq.
			- The key is written in lower case. It matches a property line whatever its letter case, and `due_date` matches `due-date`, as Logseq's parser reads them. Logseq's `getBlockProperty` matches only the key as you pass it, so `Status` finds nothing there and finds `status::` here.
			- `getBlockProperty` settles with the value as the Neovim buffer holds it, such as `done`, or with `null` when the block has no such property or can't be read. Logseq returns a parsed value, such as a set of page names for `tags::`; `lsg` returns the text, so split `a, b` yourself. To learn why a block can't be read, call `text`.
			- `upsertBlockProperty` writes `key:: value`, with `value` turned into text. A property the block has keeps its line and takes the new value. A new one goes after the block's other properties, `id::` included, and before `collapsed::`, or on the line after the block's first line when it has none, as Logseq writes it. In an empty block, the property becomes the block's only line. A `value` of `null` or `undefined` removes the property, as in Logseq.
			- `removeBlockProperty` removes the property's line.
			- A property's key names a page, and so does a `[[link]]` or `#tag` in its value, as in Logseq. When the garden has no page for them yet, the view shows the new property after you save, as it does for a new link you type.
			- Each call reads the block with `text` and writes with `edit`, so a change settles as `edit` does: with `{ landed: true, block }`, or with `{ landed: false, reason }` when someone changed the page after the read. A value with a line break, or a key that is empty or holds a space or a colon, settles as `refused` without asking Neovim. Setting a value the block already has, or removing a property it lacks, sends no edit and settles with `landed: true`. Logseq's calls return nothing.
		- ### Other pages
			- `getPage(name)` and `getPageBlocksTree(name)` read any page of the garden, as Logseq 0.10.15's [`getPage`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L542-L548) and [`getPageBlocksTree`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L770-L776) do. Both read the Neovim buffer of a page you have open, unsaved changes included, and the file otherwise:
				- ```js
				  host.onMacroRendererSlotted(async ({ element, arguments: [, page] }) => {
				    const blocks = (await host.getPageBlocksTree?.(page)) ?? [];
				    const open = [];
				    const walk = (list) => list.forEach((block) => {
				      if (/^(TODO|DOING|NOW|LATER) /.test(block.content)) open.push(block.content);
				      walk(block.children);
				    });
				    walk(blocks);
				    element.textContent = `${open.length} open tasks`;
				  });
				  ```
			- A name finds a page as Logseq finds it: by the page's name in lower case, so `Project Alpha`, `project alpha` and `PROJECT ALPHA` find the same page. Every page Logseq has is found, including a page that only a link, a tag or a property value names, a namespace parent, a journal, today's journal before it has a file, a property key's page and the pages Logseq makes in every graph, such as `TODO`. A page in a folder that `:hidden` leaves out of the graph is not found, and neither is a name with a space at either end, which Logseq keeps as part of the name.
			- An alias finds its own page, as in Logseq, not the page that lists it: `getPage("PA")` for `alias:: PA` settles with a page that has no file and no blocks, whose `alias` names the page that lists it. Call `getPage` again with that name to reach the page.
			- `getPage` settles with `{ name, originalName, "journal?", journalDay, properties, alias, file }`, or with `null` when no page has the name:
				- `name` is the name in lower case, and `originalName` is the title as the page spells it.
				- `journalDay` is the date of a journal as a number, such as `20261231`, and `null` for any other page.
				- `properties` holds the page's properties. Each key is in camel case, as Logseq gives it, such as `dueDate` for `due-date::`. Each value is text, as `getBlockProperty` returns it.
				- `alias` lists the page's aliases as `{ name }`. Logseq lists them as `{ id }`, a database id, so a plugin written for Logseq that passes `alias[0].id` to `getPage` passes `alias[0].name` here.
				- `file` is `{ path }`, the page's file relative to the garden, or `null` for a page with no file. Logseq gives the file's database id instead.
			- `getPageBlocksTree` settles with the page's blocks in order, or with `null` when no page has the name. A page with no file has no blocks. Each block holds:
				- `content`, the block's own text, as `text` returns it;
				- `properties`, as for a page;
				- `uuid`, the block's `id::` value, or `null` when the block has none. Logseq gives every block a uuid; `lsg` has one only where the file writes it;
				- `children`, the blocks under it;
				- `block`, a block name. On the page the view shows, while Neovim has that page open, the name carries the block's line and the page's version, so you can pass it to `text`, `edit`, `insert`, `remove` or the property calls. On any other page, and for the block before the first bullet, its `line` and `version` are `null`, because the host can change only the bulleted blocks of the page the view shows.
			- The text before the page's first bullet, usually the page's properties, is a first block with `"preBlock?": true`, as in Logseq.
			- Both settle with `null` when `name` is not a string, is a uuid, or the live view's server doesn't answer. Logseq also finds a page by its database id or uuid; `lsg` gives pages neither.
		- ### Pages in a namespace
			- `getPagesFromNamespace(ns)` and `getPagesTreeFromNamespace(ns)` list the pages below a [[lsg/Namespace]], as Logseq 0.10.15's [`getPagesFromNamespace`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L787-L791) and [`getPagesTreeFromNamespace`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L793-L797) do. They list the pages the `{{namespace}}` hover in Neovim lists:
				- ```js
				  host.onMacroRendererSlotted(async ({ element, arguments: [, ns] }) => {
				    const pages = (await host.getPagesFromNamespace?.(ns)) ?? [];
				    const books = pages.filter((page) => page.properties.type === 'book');
				    element.textContent = `${books.length} of ${pages.length} pages are books`;
				  });
				  ```
			- `getPagesFromNamespace` lists every page below `ns`, at every level, not only its children, as in Logseq: for `Books`, both `Books/Fiction` and `Books/Fiction/Dune`. Each page comes before the pages below it.
			- `getPagesTreeFromNamespace` lists the pages directly below `ns`, each with `children`, the pages directly below it, in the same form. A page with nothing below it has an empty `children`. Each level is sorted by name, ignoring letter case, as in Logseq.
			- Each page has the shape `getPage` gives, plus `namespace`, which names the page directly above it as `{ name }`, in lower case. Logseq gives a database id there instead.
			- As in Logseq, the list includes a namespace parent with no file, such as `Books` when only `Books/Dune` has a file, and a page that only a link, a tag or a property value names. `ns` is matched in any letter case. A page with `public:: false` is listed. A page in a folder that `:hidden` in `logseq/config.edn` leaves out of the graph is not.
			- Both settle with an empty list for a name with nothing below it, or a name no page has, as in Logseq, and with `null` when `ns` is not a string or the live view's server doesn't answer.
		- ### Blocks by uuid
			- `getBlock(block, { includeChildren })`, `getBlockProperties(block)`, `getPreviousSiblingBlock(block)` and `getNextSiblingBlock(block)` read a block anywhere in the garden, as Logseq 0.10.15's [`getBlock`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api/block.cljs#L11-L28), [`getBlockProperties`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L755-L758) and [sibling calls](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L714-L726) do. `block` is a block's `uuid` as a string, or a block's name:
				- ```js
				  host.onMacroRendererSlotted(async ({ element, arguments: [, uuid] }) => {
				    const block = await host.getBlock?.(uuid);
				    element.textContent = block ? `${block.content.split('\n')[0]} (${block.page.originalName})` : 'No block has that id';
				  });
				  ```
			- A uuid finds the block whose `id::` line holds it, on any page, in any letter case. Logseq gives every block a uuid; `lsg` has one only for a block whose file writes `id::`, such as a block you referenced with `((`. A name without a uuid, such as one `getPageBlocksTree` gives for the page the view shows, finds its block on that page.
			- Each call reads the Neovim buffer of a page you have open, unsaved changes included, and the file otherwise, as `getPage` does.
			- `getBlock` settles with the block in the shape `getPageBlocksTree` gives a block, plus `page`, `{ name, originalName }` of the page that holds it. Logseq gives `page` as `{ id }`, a database id; pass `page.name` to `getPage` instead.
				- Without `includeChildren`, `children` lists each child as `["uuid", uuid]`, as in Logseq, with `null` for a child that has no `id::`.
				- With `{ includeChildren: true }`, `children` holds the child blocks, each with its own children.
				- On the page the view shows, the block's `block` name carries its line, so you can pass it to `text`, `edit` or the property calls. On any other page its `line` is `null`.
			- `getBlockProperties` settles with the block's `properties`, with the keys in camel case, as `getPage` gives them.
			- `getPreviousSiblingBlock` and `getNextSiblingBlock` settle with the block just before or after it under the same parent, in `getBlock`'s shape, or with `null` when there is none. The text before a page's first bullet counts as the page's first block, as in Logseq.
			- Each call settles with `null` when no block has the uuid, when `block` is neither a string nor a block name, or when the live view's server doesn't answer. Logseq also takes a block's database id; `lsg` has none.
		- ### Make a page
			- `createPage(name, properties, options)` makes a page, as Logseq 0.10.15's [`createPage`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L555-L570) does, and settles with the page in the shape `getPage` gives, or with `null`:
				- ```js
				  host.registerCommandPalette?.({ key: 'new-book', label: 'New book page' }, async () => {
				    const page = await host.createPage?.('Books/Dune', { type: 'book', author: 'Frank Herbert' });
				    if (page) host.showMsg(`Made ${page.originalName}`);
				  });
				  ```
			- A name that finds a page, as `getPage` finds it, settles with that page and changes nothing, as in Logseq. That includes another letter case, an alias and a page that only a link names.
			- A new page gets a file when you give it properties, as Logseq writes one shortly after the call: the property lines, in the order you gave them. The example writes `pages/Books___Dune.md` as the lines `type:: book` and `author:: Frank Herbert`. A list value becomes its items as links, such as `tags:: [[Reading]], [[Fiction]]`. Logseq adds no empty block after the properties, so `createFirstBlock` changes nothing, and neither does `journal`.
			- A new page without properties gets no file, as in Logseq, which writes none for a page whose only block is empty. The call settles with the page all the same, but a later `getPage` finds it only once you write in it or a link names it.
			- Unless you pass `redirect: false`, Neovim opens the new page while the view follows Neovim, as a click on a link to it does, and the browser goes to the page. A page without properties shows empty, with one block to type in, as Logseq shows it. The browser leaves after your code reads the answer.
			- The name is trimmed, and `[[ ]]` around it, `#` before it and one slash at either end are taken off, as Logseq does. When that finds a page with a file, such as `[[Fruit]]`, the call settles with the page, changes nothing and opens the page unless `redirect` is `false`. A namespaced name such as `Books/Dune` makes the one page; its parent gets no file.
			- In a garden whose `:file/name-format` is `:legacy`, Logseq also writes a `title::` property for some titles, such as `Books/Dune`, and then writes a file even without properties. `lsg` writes those gardens' new pages as it writes any other's.
			- The call settles with `null` and writes nothing when the name is empty, when `format` is given and is not `markdown`, when a file is already at the new page's path, or when a Neovim buffer has that path open. It also settles with `null` when the live view's server doesn't answer in time, which can happen after the file was written. A property whose key is empty or holds a colon, or whose value is `null`, an object or text with a line break, is left out.
		- ### Rename a page
			- `renamePage(oldName, newName)` renames a page, as Logseq 0.10.15's [`renamePage`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L578-L579) does, and settles with `{ landed: true }` once Neovim has made the change, or with `{ landed: false, reason }`:
				- ```js
				  host.registerCommandPalette?.({ key: 'into-books', label: 'Move this page under Books' }, async () => {
				    const page = await host.currentPage();
				    if (page && !page.originalName.startsWith('Books/')) await host.renamePage(page.originalName, `Books/${page.originalName}`);
				  });
				  ```
			- The rename is the one [`<leader>cr`]([[lsg/Keymap/Space-cr]]) makes in Neovim: the page's file gets the new name, its namespace children follow, and every link, tag and property value that names the page changes. For a page with no file, such as one only links name, the rename changes those links. `oldName` finds the page as `getPage` finds it, in any letter case.
			- A new name that another page has merges the page into that page, with no question, as Logseq's `renamePage` asks none. The blocks of both pages stay, in the other page's file.
			- The Neovim that has the page open makes the change, or the Neovim you opened the live view from. Either one changes every file the rename touches, open or not, and leaves them unsaved, as [`<leader>cr`]([[lsg/Keymap/Space-cr]]) does; `:wa` saves them.
			- The browser stays on its page, so your code can rename many pages in a row. When the rename takes away the address of the page the browser shows, because you renamed that page or its namespace parent, or merged it into another, the browser goes to the page's new address.
			- An empty `newName` shows Logseq's error "Please use a valid name, empty name is not allowed!" and settles with `{ landed: false, reason: 'refused' }`. The same name changes nothing and settles with `landed: true`.
			- A name that finds no page, a name that is another page's alias, and a rename [`<leader>cr`]([[lsg/Keymap/Space-cr]]) refuses, such as a journal with no file, a new name that is a journal date, or a page another Neovim has open with unsaved changes, change nothing, settle with `reason: 'refused'` and log the reason with your plugin's id in the browser's console. Logseq renames an alias as a page of its own; `lsg` keeps no such page, so rename the page the alias belongs to.
		- ### Open a page or the sidebar
			- `openPage(name, { anchor, replace })` goes to a page, as Logseq 0.10.15's [`pushState`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L460-L478) does with the `page` route, and `openInSidebar(target)` opens a page or a block in the right sidebar, as [`openInRightSidebar`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L581-L586) does. Each returns a promise that settles with `true` once the browser goes or the sidebar shows the card, and with `false` otherwise:
				- ```js
				  host.registerCommandPalette?.({ key: 'random-page', label: 'Open a random book' }, async () => {
				    const books = ['Dune', 'Emma', 'Ulysses'];
				    await host.openPage(`Books/${books[Math.floor(Math.random() * books.length)]}`);
				  });
				  host.registerBlockContextMenuItem?.('Show beside the page', ({ block }) => host.openInSidebar(block));
				  ```
			- The browser goes to the page as a click on a link to it goes: Neovim opens the page while the view follows Neovim, and the browser's Back button returns. With `replace: true` the page takes the current history entry's place, as Logseq's `replaceState` does. `anchor` scrolls to a block: Logseq's `ls-block-<uuid>` becomes the block with that `id::`, and any other anchor becomes the address's `#` part as it is.
			- `name` finds the page as `getPage` finds it, in any letter case. An alias goes to the page that lists it, as a link to the alias does, because the live view has no page of its own for an alias. A journal's title in the garden's format goes to that day's journal, or to an empty journal page when the day has no file. A name no page has goes to an empty page with that title, as in Logseq. While the view follows Neovim, Neovim opens the file a link to the name would open, unwritten, and typing in the empty page's block writes Neovim's buffer of that file. The page shows what you typed once you save the file, at the same address; until then it takes no further edit, which [Issue #2593](https://github.com/codekiln/logseq-gardener/issues/2593) tracks. A name whose file exists but that finds no page, such as `pages/Secret.md` when `:hidden` lists it, logs a warning with your plugin's id and goes nowhere.
			- `pushState(route, params, query)` and `replaceState(route, params, query)` take Logseq's arguments, so `host.pushState('page', { name: 'Dune' }, { anchor })` works as in Logseq. Any route other than `page`, such as `all-pages`, logs a warning and goes nowhere.
			- `target` names a page by its name, since `lsg` gives pages no uuids as Logseq does. A block's uuid, or a block name that has one, opens that block from any page. A block name without a uuid, such as `currentBlock()` gives for a block with no `id::`, opens that block of the page shown. The browser stays on its page. The sidebar opens only on a window wide enough for it, as for Shift-click; on a narrower one the call opens nothing. A target that finds nothing logs a warning and opens nothing.
		- ### The current page and blocks
			- `currentPage()`, `currentBlock()` and `selectedBlocks()` tell a plugin what you are working on, as Logseq 0.10.15's [`getCurrentPage`, `getSelectedBlocks`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L528-L540) and [`getCurrentBlock`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L704-L712) do. Each returns a promise. A block comes back as a block name, the same as `block(element)` gives, so you can pass it to `text`, `edit`, `insert`, `remove` or the property calls:
				- ```js
				  host.registerCommandPalette?.({ key: 'mark-read', label: 'Mark as read' }, async () => {
				    const blocks = (await host.selectedBlocks()) ?? [await host.currentBlock()].filter(Boolean);
				    for (const block of blocks) await host.upsertBlockProperty(block, 'status', 'read');
				  });
				  ```
			- `currentPage()` settles with the page `getPage` gives for the page the view shows. When the view is zoomed into a block, it settles with that block's name instead, as Logseq does. A block name has a `line` and a page has a `name`, so check which one you got.
			- `currentBlock()` settles with the block whose editor is open. When no editor is open, it settles with the first selected block, as Logseq does, and with `null` when nothing is selected either.
			- `selectedBlocks()` settles with the selected blocks in page order, or with `null` when no block is selected. You select blocks with `Escape` in the editor, `Shift+Up` and `Shift+Down`, or a Shift-click.
			- Logseq gives each block's whole entity, with its content and children. `lsg` gives the name; read the text with `text(block)`.
		- ### The garden's settings
			- `getUserConfigs()` and `getCurrentGraph()` tell a plugin how the garden is set up, as Logseq 0.10.15's [`getUserConfigs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L95-L110) and [`getCurrentGraph`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L147-L153) do. Each returns a promise, and settles with `null` when `lsg lsp` gives no answer:
				- ```js
				  host.registerSlashCommand?.('Add a task', async ({ block }) => {
				    const { preferredTodo } = await host.getUserConfigs();
				    await host.insert({ block, content: `${preferredTodo} ` });
				  });
				  ```
			- `lsg lsp` reads `logseq/config.edn` on each call, so a setting you change shows in the next one. Where the file has no value, each key takes Logseq's default:
				- | Key | Source | Default |
				  | --- | --- | --- |
				  | `preferredFormat` | `:preferred-format`, in lower case | `markdown` |
				  | `preferredWorkflow` | `:preferred-workflow`: `now` when it names `now` or `NOW`, `todo` otherwise | `now` |
				  | `preferredTodo` | `LATER` for the `now` workflow, `TODO` for `todo` | `LATER` |
				  | `preferredDateFormat` | `:journal/page-title-format` | `MMM do, yyyy` |
				  | `preferredStartOfWeek` | `:start-of-week`, a day from `0` for Monday to `6` for Sunday | `6` |
				  | `showBrackets` | `:ui/show-brackets?` | `true` |
				  | `enabledJournals` | `:feature/enable-journals?` | `true` |
				  | `enabledFlashcards` | `:feature/enable-flashcards?` | `true` |
				  | `currentGraph` | the graph's address, `logseq_local_` and the garden's folder | |
				  | `preferredThemeMode` | the theme the view draws, `light` or `dark` | |
				  | `preferredLanguage` | the browser's language, such as `en-US` | |
				  | `me` | always `null`, since `lsg` has no signed-in user | |
			- Logseq also reads the older `:date-formatter` key when `:journal/page-title-format` is missing; `lsg` doesn't yet, anywhere. [Issue #2591](https://github.com/codekiln/logseq-gardener/issues/2591) tracks it.
			- `getCurrentGraph()` settles with `{ url, name, path }`: the same address as `currentGraph`, the name of the garden's folder, and the full folder, such as `/home/ada/notes`. The live view answers only on your own computer, so the folder doesn't leave it.
		- ### registerSlashCommand
			- `registerSlashCommand(label, callback)` adds a command named `label` to the `/` menu of the live web view's block editor, as Logseq 0.10.15's [`registerSlashCommand`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.user.ts#L286-L299) does with a callback. It returns a function that removes the command.
			- The menu lists the plugins' commands after `lsg`'s own, and keeps only those that match the text you type after the `/`, the same way it matches `lsg`'s own commands.
			- When you pick a plugin's command, the editor removes the `/` and the text you typed after it, as Logseq does, and saves the block's text. Once the page shows the saved text, the editor opens again with the caret where the `/` was, and the host calls `callback({ block })`, where `block` names the block in the page version that holds the saved text. Pass `block` to `text`, `edit` or `insert`:
				- ```js
				  host.registerSlashCommand?.('Add a checklist', async ({ block }) => {
				    await host.insert({ block, content: 'TODO pack' });
				  });
				  ```
			- When the save doesn't land, the editor shows why and the host doesn't call `callback`. An error that `callback` throws, or a promise it returns that rejects, is logged under the plugin's id.
			- As in Logseq, the editor is open while the callback runs, so the callback can type at the caret with `insertAtEditingCursor`. The editor saved first, so `text(block)` reads what you typed. An `edit` of the block redraws it, and the editor closes.
			- Logseq's `registerSlashCommand` also takes a list of editor steps in place of a callback. `lsg` doesn't run those steps: such a call adds no command.
		- ### registerCommandPalette
			- `registerCommandPalette({ key, label, keybinding }, callback)` adds a command named `label` to the live web view's command palette, which `Cmd+Shift+P` (`Ctrl+Shift+P` off macOS) opens, as Logseq 0.10.15's [`registerCommandPalette`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L374-L389) does. `key` names the command within your plugin. It returns a function that removes the command.
			- The palette lists your command with the view's own, and finds it by its label the same way. Its id is `plugin.<your plugin's id>/<key>`, as in Logseq, so plugin commands come first until you type.
			- `callback` receives `{ key, label, block, blocks }`. Run from the block editor, the editor saves the block's text first and opens again with the caret or selection where it was, as for a `/` command, and `block` names the block in the page version that holds the saved text. Run on selected blocks, `block` is `null`, `blocks` names the selected blocks in page order, and they stay selected. Run with neither, `block` is `null` and `blocks` is empty:
				- ```js
				  host.registerCommandPalette?.({ key: 'count-words', label: 'Count words', keybinding: { binding: 'mod+shift+e' } }, async ({ block, blocks }) => {
				    let words = 0;
				    for (const name of block ? [block] : blocks) {
				      const read = await host.text(name);
				      if (read.found) words += read.content.split(/\s+/).filter(Boolean).length;
				    }
				    console.log(`${words} words`);
				  });
				  ```
			- You can change each block in `blocks` in turn, awaiting each call, as a Logseq plugin does with its blocks' uuids: an edit to one block moves the names of the others with it. For example, `for (const name of blocks) await host.upsertBlockProperty(name, 'type', 'book')` sets `type:: book` on each selected block.
			- `keybinding.binding` is a key, such as `mod+shift+e`, or a list of keys; `keybinding.mac` replaces it on macOS. `mod` is `Cmd` on macOS and `Ctrl` elsewhere. The palette shows the key beside the label, and pressing it runs the command as the palette does. `keybinding.mode` limits where the command works: `editing` only in the block editor, `non-editing` only outside it, and `global`, the default, everywhere; the palette lists the command only where it works.
			- The host leaves a key unbound, logs a warning under your plugin's id and still registers the command, so the palette lists it without the key, when the key:
				- has neither `mod` nor `ctrl`. The editor types those keys, `alt` and `Option` ones included, and the site reads `t` and `g` as the start of its own key sequences.
				- is a sequence, such as `g n`.
				- moves the caret or deletes text, such as `mod+left` or `ctrl+backspace`.
				- is a key the live view uses, such as `mod+enter`, or a browser key, such as `mod+s` or `mod+w`.
				- is a key an earlier command already has, from your plugin or another.
			- A second command with the same `key` from the same plugin is not registered, and the host logs a warning.
			- An error that `callback` throws, or a promise it returns that rejects, is logged under the plugin's id.
		- ### registerCommandShortcut
			- `registerCommandShortcut(keybinding, callback, opts)` binds a key to `callback` in the live web view without adding a command to the palette, as Logseq 0.10.15's [`registerCommandShortcut`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.user.ts#L164-L191) does. Use it for a key that should just run your code. It returns a function that removes the key:
				- ```js
				  host.registerCommandShortcut?.('mod+shift+y', async ({ block }) => {
				    if (block) await host.upsertBlockProperty(block, 'checked', 'true');
				  }, { label: 'Mark checked' });
				  ```
			- `keybinding` is a key, such as `mod+shift+y`, which works everywhere, or an object `{ mode, binding, mac }` read as `registerCommandPalette` reads its `keybinding`. The key follows the same rules: the same modes, `mod`, `mac`, the same keys left unbound with a warning, and nothing while you type in a text field other than the block editor.
			- `callback` receives `{ key, label, block, blocks }`, as a palette command's does. `opts.label` sets `label`, and `opts.key` sets `key`. Without `opts.key`, the key is `$shortcut$` followed by the binding in snake case, such as `$shortcut$mod_shift_y`, as in Logseq, and a palette command of yours with the same key collides with it.
			- When the host leaves every key unbound, it logs a warning under your plugin's id and binds nothing, since the command has no other way to run. Logseq's own example, `mod+shift+w`, is the browser's key that closes the window, so the live view leaves it to the browser; pick a key the view and the browser don't use.
		- ### registerBlockContextMenuItem
			- `registerBlockContextMenuItem(label, callback)` adds an item named `label` to the block menu, the menu that opens when you right-click a block's bullet in the live web view, as Logseq 0.10.15's [`registerBlockContextMenuItem`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L587) does. It returns a function that removes the item.
			- The block menu lists the plugins' items after Collapse all, in the order they were added, where [Logseq draws them](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L274-L281). The menu for several selected blocks has no plugin items, as in Logseq.
			- When you choose a plugin's item, the menu closes and the host calls `callback({ block })`, where `block` names the block you right-clicked, as `registerSlashCommand` passes it. Pass `block` to `text`, `edit`, `insert`, `remove` or the property calls:
				- ```js
				  host.registerBlockContextMenuItem?.('Mark reviewed', ({ block }) =>
				    host.upsertBlockProperty(block, 'reviewed', true));
				  ```
			- An error that `callback` throws, or a promise it returns that rejects, is logged under the plugin's id.
			- Logseq calls the action with `{ uuid }`, the block's uuid. `lsg` passes `{ block }` instead, because a block has a uuid only when its file holds `id::`; `block.uuid` holds it when it does. To port a Logseq plugin, take `block` in place of `uuid` and pass it where the plugin passed the uuid.
		- ### registerPageMenuItem
			- `registerPageMenuItem(label, callback)` adds an item named `label` to the page items in More, the `...` button of the live web view, as Logseq 0.10.15's [`registerPageMenuItem`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L492-L495) adds one to the page menu. It returns a function that removes the item.
			- More lists the plugins' items right after Make public or Make private, in the order they were added, where [Logseq draws them](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page_menu.cljs#L162-L166). They show when More's page items show, so they are absent while you are zoomed into a block.
			- When you choose a plugin's item, More closes and the host calls `callback({ page })`, where `page` is the page's name in lower case, as Logseq passes it. `getPage` and `getPageBlocksTree` take that name:
				- ```js
				  host.registerPageMenuItem?.('Count words', async ({ page }) => {
				    const blocks = await host.getPageBlocksTree(page);
				    const count = (list) => list.reduce((sum, b) => sum + b.content.split(/\s+/).filter(Boolean).length + count(b.children), 0);
				    console.log(page, count(blocks ?? []));
				  });
				  ```
			- An error that `callback` throws, or a promise it returns that rejects, is logged under the plugin's id. A Logseq plugin's `registerPageMenuItem` call works as it is.
		- ### registerUIItem and provideModel
			- `host.registerUIItem(type, { key, template })` puts your plugin's own button on the page, such as one that opens today's review page, as Logseq 0.10.15's [`registerUIItem`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L487-L490) does, in the live web view. With `type` `toolbar`, the button shows in the header just before More, where Logseq's header draws plugin buttons; with `pagebar`, it shows to the right of the page title. `template` is an HTML string. `host.provideModel(model)` gives the functions the template's elements call: an element with `data-on-click="name"` calls `model.name` when the person clicks it.
				- ```js
				  export default { id: 'review-button', apiVersion: 1, setup(host) {
				    host.provideModel?.({
				      openReview: () => host.createPage('Review', {}, { redirect: true }),
				    });
				    host.registerUIItem?.('toolbar', {
				      key: 'review',
				      template: '<a class="button" data-on-click="openReview" title="Open the review page">Review</a>',
				    });
				  } };
				  ```
			- Besides `click`, an element can name a function for `dblclick`, `contextmenu`, `focus`, `focusin`, `focusout`, `blur`, `keydown`, `keyup`, `keypress`, `change` and `input`, such as `data-on-change="pickColumn"`, as in Logseq. The function receives `{ type, value, id, className, dataset }` of the element that names it, and `rect`, its position on the screen, when the element also has `data-rect`. Add `data-prevent-default="true"` to stop the browser's own action, such as following a link.
			- `registerUIItem` returns a function that removes the button. A later call with the same `key` replaces your button, and a call with an empty template removes it. A key names a button within your plugin only. Buttons of one type show in the order of their keys, and buttons with one key from different plugins in the order of the plugins' ids.
			- `provideModel` adds to the functions you gave before, and returns the host. It can come before or after `registerUIItem`: the host looks the function up when the event happens. A function that throws, a promise that rejects and a name your model lacks are logged under the plugin's id.
			- The host drops `<script>` elements, `on…` attributes such as `onclick`, and `javascript:` links from the template, as Logseq cleans templates. Style the button with `provideStyle`.
			- Each button sits in the elements Logseq draws, so a Logseq plugin's CSS finds it: an outer `div` with the id `injected-ui-item-<key>-<plugin id>` and the class `injected-ui-item-toolbar` or `injected-ui-item-pagebar`, holding a `div` with the id `<plugin id>--<key>` that holds your template.
			- Your buttons stay while the page changes. The buttons beside the title hide while you are zoomed into a block, as Logseq shows no page title there. The host removes your buttons when `setup` throws and when the page unloads. A Logseq plugin's `registerUIItem` and `provideModel` calls work as they are. Logseq's puzzle button, which lets a person pin some toolbar buttons and hide the rest, isn't in `lsg`: every toolbar button shows, as in Logseq before the person pins any.
		- ### showMsg and closeMsg
			- `host.showMsg(content, status, { key, timeout })` tells the person what your plugin did, such as "Copied 3 blocks", in a notice at the top right of the live web view, as Logseq 0.10.15's [`logseq.UI.showMsg`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L883-L890) does. `status` is `success`, the default, `warning` or `error`, and sets the notice's icon and color; any other string shows an information icon.
			- The notice closes itself as [Logseq's does](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/notification.cljs#L17-L39): after `timeout` milliseconds, or after 2 seconds with no `timeout`. An `error` with no `timeout`, and any notice with a `timeout` of `0`, stays until the person closes it with its close button or with Clear all, which shows when more than one notice is open.
			- A call with the `key` of a notice that is open replaces that notice's text and status and starts its timeout again, so a plugin can show progress in one notice. `showMsg` returns a promise of the key: yours, or a new one when you gave none. `host.closeMsg(key)` closes the notice.
				- ```js
				  await host.showMsg?.('Syncing 1 of 3', 'success', { key: 'sync', timeout: 0 });
				  await host.showMsg?.('Syncing 2 of 3', 'success', { key: 'sync', timeout: 0 });
				  host.closeMsg?.('sync');
				  ```
			- The notice shows `content` as text, never as HTML. Logseq draws content that starts with `[:` as Hiccup, a way to write HTML as Clojure data; `lsg` shows it as written, because the browser has no Hiccup reader. A Logseq plugin's other `showMsg` calls work as they are.
			- A screen reader announces each notice: an `error` as an alert, any other as a status.
		- ### Settings
			- A plugin in the live web view keeps its settings where Logseq 0.10.15 keeps them, in `~/.logseq/settings/<plugin id>.json` ([plugin.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/electron/electron/plugin.cljs#L260-L261)), where the id is your manifest's `id`. A plugin that has the same id as a Logseq plugin shares that plugin's settings, so a person moving from Logseq keeps the settings they chose.
			- Only the garden's own plugins, the ones `:lsg/live-plugins` lists, keep settings. The plugins `:lsg/plugins` turns on read `{}`.
			- `host.settings` holds the file's object, frozen, from the start of `setup`. A missing file reads as `{}`, and reading doesn't create it.
			- `host.useSettingsSchema(schema)` takes Logseq's schema, a list of items with `key` and `default`, and fills each key your settings lack with its `default`, as Logseq's [`mergeSettingsWithSchema`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/helpers.ts#L542-L555) does. It writes those defaults into the file, as Logseq does, so a person finds every setting there. It returns the host.
			- `host.updateSettings(attrs)` merges `attrs` into the file's settings as Logseq's [`deepMerge`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/helpers.ts#L55-L58) does: an object merges key by key, and an array or any other value replaces what was there. It saves the file as Logseq does, as JSON indented by two spaces. It returns a promise that settles with `{ saved: true }`, or with `{ saved: false, reason }`:
				- `unreadable`: the file holds something other than a JSON object, and the host leaves it as it is.
				- `refused`: `attrs` is not an object, the plugin isn't one `:lsg/live-plugins` lists, the file kept changing under the host, or the live view's server refused the request or didn't answer.
			- When another program changed the file since the host read it, the host merges `attrs` into that change, so neither change is lost. When the file is a link, such as into a dotfiles repository, the host writes the file it links to.
			- `host.onSettingsChanged(listener)` calls `listener(settings, previous)` each time `host.settings` changes: after `updateSettings`, and when any other program changes the file, such as Logseq or a text editor. Logseq itself hears only its own changes. It returns a function that removes the listener. While a plugin listens, the page keeps one request open to the live view's server.
				- ```js
				  host.useSettingsSchema?.([{ key: 'tag', type: 'string', default: 'kanban', title: 'Tag', description: 'The tag the board reads' }]);
				  let tag = host.settings?.tag;
				  host.onSettingsChanged?.((settings) => { tag = settings.tag; });
				  ```
			- ### The settings form
				- A person changes your settings in a form the live web view draws from your schema, as Logseq 0.10.15's [plugin settings panel](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/plugins_settings.cljs#L28-L141) does. The command palette lists `Settings: <plugin id>` for each plugin with a schema, and `host.showSettingsUI()` opens the form from your plugin, such as from a button. `host.hideSettingsUI()` closes it.
				- The form draws a row for each schema item, with its `key`, `title` and `description`:
					- `string` and `number`: a text box, or the input `inputAs` names: `color`, `date`, `datetime-local`, `range` or `textarea`.
					- `boolean`: a switch.
					- `enum`: a list of `enumChoices`, or radio buttons or checkboxes when `enumPicker` is `radio` or `checkbox`.
					- `object`: its value as JSON, and where the settings file is, because the browser can't open the file for the person.
					- `heading`: a heading with no value.
				- Each change saves its key as `updateSettings` does, so your `onSettingsChanged` listener hears it. A text box saves a second after the person stops typing, as Logseq's does, and saves its text: a `number` item you read back after an edit holds a string such as `"5"`, as it does in Logseq. A save that fails shows an error notice that names the key.
				- Write each `description` in Markdown. The form draws its links, code, emphasis, lists and the inline HTML you write, such as `<kbd>`, as Logseq's panel does, and a link opens in a new tab. The form leaves out scripts, styles, event handlers and any address that isn't a web, mail or relative address, so a description can't run code.
		- ### In the live web view
			- The live web view loads the host, the plugins that `:lsg/plugins` turns on, and the garden's own plugins that `:lsg/live-plugins` in `logseq/config.edn` lists. It doesn't read `--plugin`.
			- `:lsg/live-plugins` is a vector of manifest paths, relative to the garden's folder:
			- ```clojure
			  :lsg/live-plugins ["plugins/scratch-clear/lsg-plugin.json"]
			  ```
			- Each path uses `/`, has no empty, `.` or `..` segment, ends in `.json`, passes through no symlink and names a regular file, so the code that runs sits in the garden's folder. The manifest gets the same checks as under `--plugin`.
			- The live view runs no build step: it refuses a listed manifest with a `build` section, because it would run the program each time you save.
			- When the key or a manifest can't be used, the browser shows `cannot prepare the garden:` and the reason, which names `:lsg/live-plugins` or the manifest. The view tries again after you save `config.edn` or a page.
			- `lsg publish` and `lsg preview` ignore `:lsg/live-plugins`.
			- The host imports its live module before it sets up plugins, and leaves links and history to the browser: a link loads the next page normally.
			- The view never offers to reload a page because the page changed.
			- A plugin written for version 1, with an `onPageAdopted` listener and no `onPageChanged` listener, keeps working: after each change, the host replaces `<main>` with a new element as the server drew it, runs `lsg`'s page initializers on it, and calls that plugin's `onPageAdopted` listeners again with a new signal, after aborting the old one. Plugins that listen for changes then receive every block as `changed`, and their `onPageAdopted` signal stays. Persistent regions stay, so a playing recording keeps playing.
			- When every plugin listens for changes, the host updates only the blocks that changed, which is faster on a long page.
			- A plugin that has both listeners keeps its `onPageAdopted` work on the old `<main>` while another plugin forces a fresh one, until the reader leaves the page. Such a plugin sets up per-block work from `onPageChanged` instead.
			- A first-party plugin's page metadata follows your typing: the view runs the plugin's build step on the page you changed, and when the page metadata changes, the host replaces it before it calls plugins, so the next `onPageAdopted` call of a plugin that listens only for adoption gets the new `metadata`, and a plugin whose entry appears as you type loads then. A plugin that also listens for changes keeps the metadata it had until the reader leaves the page.
	- ## Navigation
		- On a site with plugins, the host owns navigation. A plain left click on a link to another page of the site, and Back and Forward between such pages, adopt the next page in the same document. The host takes these steps in order:
			- Fetch and parse the page. A response overtaken by a newer navigation is dropped.
			- Compare its `revision` with the current page's. When they differ, the site was rebuilt: the current page stays, and a notice offers a link that loads the new version normally, so a playing recording is not cut off.
			- Abort the current page's signal.
			- Replace `<main>`, the title and the page metadata, update the left sidebar and the header's page-specific buttons, add any styles and scripts the new page needs, and push a history entry.
			- Run `lsg`'s page initializers on the new `<main>`: the remembered Properties choice, outline arrows and zoom, references, All pages, journals, queries, theme controls and the right sidebar's Page graph card, which then draws the new page. Videos, View as slides, flashcard reviews and the rest of the right sidebar listen on the document, so they work on the new page without an initializer. Other scripts register more with `window.logseqGardenerPage`, which [[lsg/Ref/Host-Integration-API]] describes.
			- Notify plugins.
			- Reveal the fragment, as a full page load would, and move focus to it.
		- A fetch failure, or a page without metadata such as the graph view, loads normally.
		- Modified clicks, links with a `target` or `download` attribute, and links within the same page keep their usual behaviour.
	- ## Trust
		- Plugins run in the reader's browser with the page's full access; the publisher does not sandbox them. The publisher limits the data that reaches a plugin to the page properties readers can already see. [[lsg/Static-Publishing]] describes what that means for choosing plugins.
