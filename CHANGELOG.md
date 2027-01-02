# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.341](https://github.com/codekiln/logseq-gardener/compare/v0.0.340...v0.0.341) - 2027-01-02

- Added `host.getPagesFromNamespace` and `host.getPagesTreeFromNamespace`, so a live view plugin can list the pages in a namespace (#2595)

## [0.0.340](https://github.com/codekiln/logseq-gardener/compare/v0.0.339...v0.0.340) - 2027-01-02

- Added `host.getUserConfigs()` and `host.getCurrentGraph()` for live view plugins, so a plugin names journals in the garden's date format and writes tasks with its `TODO` or `LATER` (#2592)

## [0.0.339](https://github.com/codekiln/logseq-gardener/compare/v0.0.338...v0.0.339) - 2027-01-02

- Added an empty page in the live view when a plugin's `host.openPage` or `host.pushState` goes to a name no page has, as in Logseq (#2590)
- Added typing in the empty block of a new page or an empty journal in the live view, while Neovim holds the page's file (#2590)
- Fixed `host.createPage` without properties leaving the browser on the page it was on (#2590)

## [0.0.338](https://github.com/codekiln/logseq-gardener/compare/v0.0.337...v0.0.338) - 2027-01-02

- Added `host.openPage`, `host.pushState` and `host.replaceState` so a live view plugin can go to a page, as Logseq's `logseq.App.pushState` does (#2560)
- Added `host.openInSidebar` so a live view plugin can open a page or block in the right sidebar, as Logseq's `openInRightSidebar` does (#2560)

## [0.0.337](https://github.com/codekiln/logseq-gardener/compare/v0.0.336...v0.0.337) - 2027-01-02

- Added `host.insertAtEditingCursor`, `host.getEditingCursorPosition` and `host.getEditingBlockContent` for live view plugins, so a plugin can type at the caret in the block editor as a Logseq plugin does (#2564)
- Changed a plugin's `/` command, palette command and key in the live view to leave the block editor open while they run, as in Logseq (#2564)

## [0.0.336](https://github.com/codekiln/logseq-gardener/compare/v0.0.335...v0.0.336) - 2027-01-02

- Added `host.registerCommandShortcut` so a live view plugin can bind a key without adding a command to the palette (#2549)

## [0.0.335](https://github.com/codekiln/logseq-gardener/compare/v0.0.334...v0.0.335) - 2027-01-02

- Added `host.insertBatch` for live view plugins, which adds a tree of blocks with their properties in one edit, as Logseq's `insertBatchBlock` does (#2553)

## [0.0.334](https://github.com/codekiln/logseq-gardener/compare/v0.0.333...v0.0.334) - 2027-01-02

- Added `host.setBlockCollapsed` so a live view plugin can fold, unfold or toggle a block, as Logseq's `setBlockCollapsed` does (#2554)

## [0.0.333](https://github.com/codekiln/logseq-gardener/compare/v0.0.332...v0.0.333) - 2027-01-02

- Added `host.renamePage` for live view plugins, which renames a page, its namespace children and every link to it through Neovim, as Logseq's `renamePage` does (#2535)

## [0.0.332](https://github.com/codekiln/logseq-gardener/compare/v0.0.331...v0.0.332) - 2027-01-02

- Added `host.registerUIItem` and `host.provideModel`, so a live view plugin can put its own button in the header or beside the page title, as Logseq plugins do (#2529)

## [0.0.331](https://github.com/codekiln/logseq-gardener/compare/v0.0.330...v0.0.331) - 2027-01-02

- Added Markdown formatting to each setting's description in the live view's plugin settings form, as Logseq shows it (#2539)

## [0.0.330](https://github.com/codekiln/logseq-gardener/compare/v0.0.329...v0.0.330) - 2027-01-02

- Added a settings form for live view plugins: run `Settings: <plugin id>` from the command palette, or call `host.showSettingsUI()` from the plugin, to change its settings without editing `~/.logseq/settings/<plugin id>.json` (#2506)

## [0.0.329](https://github.com/codekiln/logseq-gardener/compare/v0.0.328...v0.0.329) - 2027-01-02

- Added renaming a page in the live view by clicking its title, as in Logseq: Neovim renames the file and its links, and the browser follows the page (#2528)

## [0.0.328](https://github.com/codekiln/logseq-gardener/compare/v0.0.327...v0.0.328) - 2027-01-02

- Added `host.moveBlock` for live view plugins, which moves a block with its children where Logseq's `moveBlock` puts it, as one undo step in Neovim (#2524)

## [0.0.327](https://github.com/codekiln/logseq-gardener/compare/v0.0.326...v0.0.327) - 2027-01-02

- Added `host.createPage` for live view plugins, which makes a page as Logseq's `createPage` does and opens it in Neovim and the browser (#2515)

## [0.0.326](https://github.com/codekiln/logseq-gardener/compare/v0.0.325...v0.0.326) - 2027-01-02

- Added `host.provideStyle` for live view plugins, so a plugin can restyle the page, such as showing finished tasks without a line through (#2498)
- Added `g n`, `g p` and `g t` to the live view, to go to the next or previous day's journal and to tomorrow's, in the browser and in Neovim (#2504)

## [0.0.325](https://github.com/codekiln/logseq-gardener/compare/v0.0.324...v0.0.325) - 2027-01-02

- Added `\D` and `:Lsg delete` to delete the page you're on, as Logseq's Delete page does: it asks first, moves the file to `logseq/.recycle/` and keeps the links to the page (#2503)
- Added Delete page to the live view's More and to the page title's right-click menu (#2503)

## [0.0.324](https://github.com/codekiln/logseq-gardener/compare/v0.0.323...v0.0.324) - 2027-01-02

- Added `host.showMsg` and `host.closeMsg` for live view plugins, so a plugin can tell you what it did in a notice at the top right, as Logseq's `showMsg` does (#2496)
- Added a right-click on the page's title in the live view to open Logseq's page menu at the pointer (#2494)
- Changed the live view's warnings that belong to no block, such as "Template already exists!", to show as notices at the top right, as in Logseq (#2496)

## [0.0.323](https://github.com/codekiln/logseq-gardener/compare/v0.0.322...v0.0.323) - 2027-01-01

- Added `host.settings`, `host.useSettingsSchema`, `host.updateSettings` and `host.onSettingsChanged` for live view plugins, which keep their settings in `~/.logseq/settings/<plugin id>.json`, as in Logseq (#2472)
- Made a link to a page that has no file yet open its page in the live view of `\V` before you save, as Logseq does (#2479)

## [0.0.322](https://github.com/codekiln/logseq-gardener/compare/v0.0.321...v0.0.322) - 2027-01-01

- Added `host.registerPageMenuItem` for live view plugins, so a plugin can add an item to the page items in More, as Logseq's `registerPageMenuItem` does (#2473)

## [0.0.321](https://github.com/codekiln/logseq-gardener/compare/v0.0.320...v0.0.321) - 2027-01-01

- Added Logseq's page items to More in the live view: Add to favorites, Copy page URL, Open in directory, Open with default app, and Make public or Make private (#2458)

## [0.0.320](https://github.com/codekiln/logseq-gardener/compare/v0.0.319...v0.0.320) - 2027-01-01

- Added dragging a block by its bullet in the live view, to drop it before, after or under another block on the page (#2453)

## [0.0.319](https://github.com/codekiln/logseq-gardener/compare/v0.0.318...v0.0.319) - 2027-01-01

- Made the live view of `\V` draw a link to a page that has no file yet as you type it, before you save, as Logseq does (#2451)

## [0.0.318](https://github.com/codekiln/logseq-gardener/compare/v0.0.317...v0.0.318) - 2027-01-01

- Added `host.currentPage()`, `host.currentBlock()` and `host.selectedBlocks()`, so a live view plugin can act on the page shown, the block you are editing or the blocks you selected (#2450)

## [0.0.317](https://github.com/codekiln/logseq-gardener/compare/v0.0.316...v0.0.317) - 2027-01-01

- Fixed `Enter` on the zoomed block in the live view adding the new block outside the zoom and zooming out; it now adds the block's first child, as in Logseq (#2439)

## [0.0.316](https://github.com/codekiln/logseq-gardener/compare/v0.0.315...v0.0.316) - 2027-01-01

- Added PNG to the live view's Copy / Export as.. dialog, to copy or save a block as an image from its bullet menu, as Logseq does (#2429)
- Fixed a live view plugin command run on several selected blocks changing only the first and leaving the rest `stale` (#2426)

## [0.0.315](https://github.com/codekiln/logseq-gardener/compare/v0.0.314...v0.0.315) - 2027-01-01

- Added `host.getPage` and `host.getPageBlocksTree`, so a live view plugin can read another page of the garden and its blocks (#2424)
- Fixed `g h` going to the Journals view when `:default-home` names a namespace parent that has no file of its own (#2424)

## [0.0.314](https://github.com/codekiln/logseq-gardener/compare/v0.0.313...v0.0.314) - 2027-01-01

- Added a block's `background-color::` to the published site and the live view, drawn in Logseq's colors (#2416)
- Added Logseq's row of color swatches to the live view's block menu, to color a block or the selected blocks, or remove the color (#2416)

## [0.0.313](https://github.com/codekiln/logseq-gardener/compare/v0.0.312...v0.0.313) - 2027-01-01

- Added Make a Template to the live view's block menu, which asks for a name and refuses one another template already has, as Logseq does (#2414)
- Fixed folding a code block from the live view writing `collapsed:: true` inside the code (#2414)

## [0.0.312](https://github.com/codekiln/logseq-gardener/compare/v0.0.311...v0.0.312) - 2027-01-01

- Added zooming Neovim and the live view together: `\z` and `\Z` in Neovim zoom the browser into the same block, and a zoom in the browser zooms the Neovim window that shows the page (#2415)
- Fixed the live view's address pointing at the home page after a zoom, so reloading the browser left the page (#2415)

## [0.0.311](https://github.com/codekiln/logseq-gardener/compare/v0.0.310...v0.0.311) - 2027-01-01

- Added Copy / Export as.. to the live view's block menus, to copy blocks as text, OPML or HTML with Logseq's options (#2405)

## [0.0.310](https://github.com/codekiln/logseq-gardener/compare/v0.0.309...v0.0.310) - 2027-01-01

- Added `host.onMacroRendererSlotted` for site plugins, so a plugin can draw its own view where a block writes `{{renderer :name, …}}`, on the published site and in the live view (#2403)
- Added `Cmd+.` and `Cmd+,` (`Alt+Right` and `Alt+Left` off macOS) to zoom into the edited block and out again in the live view, as in Logseq (#2398)
- Fixed the live view showing old text after zooming into a block with its bullet and then changing the page in Neovim (#2398)

## [0.0.309](https://github.com/codekiln/logseq-gardener/compare/v0.0.308...v0.0.309) - 2027-01-01

- Added `Mod+O` to follow the link nearest the caret, and `Mod+Shift+O` to open it in the right sidebar, from the live view's block editor (#2394)

## [0.0.308](https://github.com/codekiln/logseq-gardener/compare/v0.0.307...v0.0.308) - 2027-01-01

- Added `Cmd+;` (`Ctrl+;` off macOS) to fold or open the edited or selected blocks in the live view, and `Opt+Up` and `Opt+Down` (`Alt` off macOS) to select the block above or below, as in Logseq (#2392)

## [0.0.307](https://github.com/codekiln/logseq-gardener/compare/v0.0.306...v0.0.307) - 2027-01-01

- Added Logseq's row of heading buttons to the live view's block menu: `H1` to `H6`, Auto heading and Remove heading, for one block or every selected block (#2376)

## [0.0.306](https://github.com/codekiln/logseq-gardener/compare/v0.0.305...v0.0.306) - 2027-01-01

- Added `host.registerBlockContextMenuItem` so a live view plugin can add its own item to a block's right-click menu (#2368)
- Reduced the memory `lsg lsp` uses on a large garden (#2306)

## [0.0.305](https://github.com/codekiln/logseq-gardener/compare/v0.0.304...v0.0.305) - 2027-01-01

- Added `host.registerCommandPalette` for live view plugins, so a plugin's command shows up in the `Cmd+Shift+P` palette and can have a key of its own (#2360)

## [0.0.304](https://github.com/codekiln/logseq-gardener/compare/v0.0.303...v0.0.304) - 2027-01-01

- Fixed the live view keeping a page's old blocks after every block was deleted: the page now shows one empty block to click into, as Logseq does (#2356)

## [0.0.303](https://github.com/codekiln/logseq-gardener/compare/v0.0.302...v0.0.303) - 2027-01-01

- Added a right-click menu on a block's bullet, and on the selected blocks, in the live view, with Logseq's Copy block ref, Copy block embed, Cut, Delete, Make a Flashcard, Toggle number list, Expand all and Collapse all (#2349)

## [0.0.302](https://github.com/codekiln/logseq-gardener/compare/v0.0.301...v0.0.302) - 2027-01-01

- Added `Cmd+Shift+P` (`Ctrl+Shift+P` off macOS) in the live view to find a command by name, see its key and run it, as Logseq's command palette does (#2352)

## [0.0.301](https://github.com/codekiln/logseq-gardener/compare/v0.0.300...v0.0.301) - 2027-01-01

- Added `Cmd+Shift+A` (`Ctrl+Shift+A` off macOS) in the live view to select every block on the page, as Logseq does (#2342)

## [0.0.300](https://github.com/codekiln/logseq-gardener/compare/v0.0.299...v0.0.300) - 2027-01-01

- Added `host.getBlockProperty`, `host.upsertBlockProperty` and `host.removeBlockProperty` to the live view's plugin host, so a plugin can set a property such as `status:: done` on a block without rewriting its text (#2340)

## [0.0.299](https://github.com/codekiln/logseq-gardener/compare/v0.0.298...v0.0.299) - 2027-01-01

- Added `Mod+Up`, `Mod+Down` and `t o` to fold and unfold blocks in the live view, as in Logseq (#2336)

## [0.0.298](https://github.com/codekiln/logseq-gardener/compare/v0.0.297...v0.0.298) - 2027-01-01

- Added `Mod+Enter` on selected blocks in the live view, to move each of them to its next task state in one change, as in Logseq (#2326)

## [0.0.297](https://github.com/codekiln/logseq-gardener/compare/v0.0.296...v0.0.297) - 2027-01-01

- Added pasting an image, or dropping any file, in the live view's block editor: the file goes into `assets/` and its link goes in at the caret, as in Logseq (#2319)
- Fixed a live view plugin's `host.insert` under a page's last block, and Enter at the end of the last block, reporting the edit as stale although the block was added (#2316)

## [0.0.296](https://github.com/codekiln/logseq-gardener/compare/v0.0.295...v0.0.296) - 2027-01-01

- Added pasting a list or headings copied from a web page in the live view's block editor as blocks, with their nesting kept, as in Logseq (#2315)
- Added `Cmd+Shift+V` (`Ctrl+Shift+V` off macOS) in the live view's block editor to paste only the plain text at the cursor, as in Logseq (#2315)

## [0.0.295](https://github.com/codekiln/logseq-gardener/compare/v0.0.294...v0.0.295) - 2027-01-01

- Fixed the live view waiting for `:w` after you reference a block with `((`; the reference now shows the block's text at once, even when the block's page is unsaved in another buffer (#2302)

## [0.0.294](https://github.com/codekiln/logseq-gardener/compare/v0.0.293...v0.0.294) - 2027-01-01

- Added `Cmd+Enter` (`Ctrl+Enter` off macOS) in the live view's block editor to move a block to its next task state, as in Logseq (#2276)
- Added `\fb`, `\fi`, `\fh` and `\fs` in Visual mode to bold, italicize, highlight or strike through the selected text in Neovim, or take the markers off, as Logseq's `Cmd+B`, `Cmd+I`, `Cmd+Shift+H` and `Cmd+Shift+S` do (#2305)

## [0.0.293](https://github.com/codekiln/logseq-gardener/compare/v0.0.292...v0.0.293) - 2027-01-01

- Added pasting an outline or paragraphs in the live view's block editor as separate blocks, with their nesting kept, as in Logseq (#2274)
- Reduced the memory `lsg lsp` uses on a large garden by about a tenth (#2304)

## [0.0.292](https://github.com/codekiln/logseq-gardener/compare/v0.0.291...v0.0.292) - 2026-12-31

- Added Tab, Shift+Tab and the move keys for the blocks selected in the live view, which move them together in one undo step (#2293)
- Added `Mod+C` and `Mod+X` to copy and cut the blocks selected in the live view as a Markdown outline (#2293)

## [0.0.291](https://github.com/codekiln/logseq-gardener/compare/v0.0.290...v0.0.291) - 2026-12-31

- Added `host.registerSlashCommand` so a live view plugin can add its own command to the block editor's `/` menu (#2286)

## [0.0.290](https://github.com/codekiln/logseq-gardener/compare/v0.0.289...v0.0.290) - 2026-12-31

- Added `Cmd+B`, `Cmd+I`, `Cmd+Shift+H`, `Cmd+Shift+S` and `Cmd+L` (`Ctrl` off macOS) to bold, italicize, highlight, strike through and link text in the live view's block editor, as in Logseq (#2291)

## [0.0.289](https://github.com/codekiln/logseq-gardener/compare/v0.0.288...v0.0.289) - 2026-12-31

- Added block selection to the live view: `Escape` in the block editor selects the block, `Shift+Up`, `Shift+Down` and `Shift+click` select more, and `Backspace` or `Delete` removes the selected blocks in one undo step (#2275)

## [0.0.288](https://github.com/codekiln/logseq-gardener/compare/v0.0.287...v0.0.288) - 2026-12-31

- Added block references to the live view's block editor: type `((` and some words to pick a block, and a block without an `id::` gains one, as in Logseq (#2262)

## [0.0.287](https://github.com/codekiln/logseq-gardener/compare/v0.0.286...v0.0.287) - 2026-12-31

- Added Logseq's `/` and `<` commands to the live view's block editor, such as `/TODO`, `/h2`, `/Link`, `<quote` and templates (#2259)

## [0.0.286](https://github.com/codekiln/logseq-gardener/compare/v0.0.285...v0.0.286) - 2026-12-31

- Added `Up` and `Down` in the live view's block editor to move to the block above or below, as in Logseq (#2244)
- Fixed the live view mixing up a folded block and its first child after you leave the folded block's box (#2244)

## [0.0.285](https://github.com/codekiln/logseq-gardener/compare/v0.0.284...v0.0.285) - 2026-12-31

- Added `Mod+Z` to undo and `Mod+Shift+Z` or `Mod+Y` to redo in the live view, through Neovim's undo, so the browser and Neovim share one history (#2251)

## [0.0.284](https://github.com/codekiln/logseq-gardener/compare/v0.0.283...v0.0.284) - 2026-12-31

- Added a completion menu to the live view's block editor: type `[[`, `#` or `::` to pick a page name, tag or property value, as in Logseq (#2245)
- Fixed the live view in the browser keeping the mark on a block after `<Space>uV` turned following off (#2249)

## [0.0.283](https://github.com/codekiln/logseq-gardener/compare/v0.0.282...v0.0.283) - 2026-12-31

- Added `host.insert` and `host.remove`, so a live view plugin can add a block next to or under another one, and remove a block with its children, in the Neovim buffer (#2223)
- Changed `<Tab>` and `<S-Tab>` in Neovim to indent and outdent blocks through `lsg lsp`, so they move blocks exactly as Tab does in the live view (#2228)
- Fixed the live view reporting a block as removed, after Backspace on the first block or from a plugin, when Neovim had dropped the removal (#2223)
- Fixed the live view keeping the old `custom.css`, or showing no reason the garden can't be prepared, when the browser connected after the change (#2230)
- Fixed the live view showing a page as it was before a save, when the save came between opening the page and the browser connecting (#2230)
- Fixed the live view still saying it can't prepare the garden after the fix was saved, while the page waited for a save (#2230)

## [0.0.282](https://github.com/codekiln/logseq-gardener/compare/v0.0.281...v0.0.282) - 2026-12-31

- Added moving Neovim's cursor to the block you click in the live view, while `<leader>uV` following is on (#2207)
- Fixed the live view sometimes staying on the old page when you switched pages in Neovim just as the browser connected (#2220)

## [0.0.281](https://github.com/codekiln/logseq-gardener/compare/v0.0.280...v0.0.281) - 2026-12-31

- Added `Mod+Shift+Up` and `Mod+Shift+Down` (`Alt+Shift+Up` and `Alt+Shift+Down` off macOS) to move a block with its children in the live view's block editor (#2212)
- Fixed a build plugin sometimes failing with `Text file busy` on Linux when its script was written just before `lsg build` started it (#2222)

## [0.0.280](https://github.com/codekiln/logseq-gardener/compare/v0.0.279...v0.0.280) - 2026-12-31

- Added Backspace at the start of a block and Delete at the end of one to join blocks in the live view's block editor, and to remove an empty block (#2214)

## [0.0.279](https://github.com/codekiln/logseq-gardener/compare/v0.0.278...v0.0.279) - 2026-12-31

- Added checking and unchecking a task with its checkbox in the live view (#2192)

## [0.0.278](https://github.com/codekiln/logseq-gardener/compare/v0.0.277...v0.0.278) - 2026-12-31

- Added today's journal template to the Journals view (`\ja`, `:Lsg journals`): when today's journal has no file or an empty one, the view shows the template that `:default-templates {:journals …}` names, and `:w` saves it (#2109)

## [0.0.277](https://github.com/codekiln/logseq-gardener/compare/v0.0.276...v0.0.277) - 2026-12-31

- Added opening the page you click in the live view in Neovim, so you can edit it from the browser or from Neovim; `<Space>uV` turns this off with the rest of following (#2201)

## [0.0.276](https://github.com/codekiln/logseq-gardener/compare/v0.0.275...v0.0.276) - 2026-12-31

- Made a click on a block's arrow in the live view write `collapsed:: true` to the page in Neovim, or remove it, as Logseq does (#2193)

## [0.0.275](https://github.com/codekiln/logseq-gardener/compare/v0.0.274...v0.0.275) - 2026-12-31

- Added Enter, Tab and Shift+Tab to the live view's block editor, so you can write an outline in the browser: Enter starts the next block, and Tab and Shift+Tab indent and outdent it (#2184)
- Changed Escape in the live view's block editor to keep your text, as Logseq does; press `u` in Neovim to undo it (#2184)

## [0.0.274](https://github.com/codekiln/logseq-gardener/compare/v0.0.273...v0.0.274) - 2026-12-31

- Added the live view marking the block under Neovim's cursor and scrolling to it, so on a long page the block you are writing stays in view; `<leader>uV` turns it off with page following (#2175)

## [0.0.273](https://github.com/codekiln/logseq-gardener/compare/v0.0.272...v0.0.273) - 2026-12-31

- Added the garden's `logseq/custom.css` to the live view and `lsg preview`, as Logseq loads it, and the open page takes the new styles when you save the file (#2169)
- Made the live view (`\V`) redraw today's journal and pages with a query as you type, with the query results following your changes, instead of waiting for a save (#2171)

## [0.0.272](https://github.com/codekiln/logseq-gardener/compare/v0.0.271...v0.0.272) - 2026-12-31

- Added the live view following each page you switch to in Neovim, so `\V` is needed only once; `<leader>uV` keeps the browser where it is (#2170)

## [0.0.271](https://github.com/codekiln/logseq-gardener/compare/v0.0.270...v0.0.271) - 2026-12-31

- Fixed the live web view waiting for a save before it redrew a page that `page-maturity`, `podcast-episode`, `sequence-header` or `ableton-set` serves, so these plugins now follow your typing (#2146)

## [0.0.270](https://github.com/codekiln/logseq-gardener/compare/v0.0.269...v0.0.270) - 2026-12-31

- Added `:lsg/live-plugins` in `logseq/config.edn`, which loads a garden's own site plugins in the live web view, so a plugin can change a block in the Neovim buffer with `host.edit` (#2148)
- Added `host.text` to the live web view's plugin host, so a plugin can read a block's text from the Neovim buffer and change part of it with `host.edit` without losing the block's links or properties (#2147)

## [0.0.269](https://github.com/codekiln/logseq-gardener/compare/v0.0.268...v0.0.269) - 2026-12-31

- Added `host.onPageChanged` and `host.block` to the site plugin host, so a plugin can follow which blocks of a page change and name a block by its `id::` (#2135)
- Added plugins to the live web view: the plugins a garden turns on with `:lsg/plugins` now run there, and a plugin can change a block in the unsaved Neovim buffer with `host.edit` (#2135)
- Added `Link` and `Image link` to the `/` menu: they write `[]()` and `![]()` with the cursor at the URL, and `Tab` moves it to the label (#2092)

## [0.0.268](https://github.com/codekiln/logseq-gardener/compare/v0.0.267...v0.0.268) - 2026-12-31

- No changes for people who use `lsg`; the developers changed only how `lsg` is built and tested

## [0.0.267](https://github.com/codekiln/logseq-gardener/compare/v0.0.266...v0.0.267) - 2026-12-31

- Fixed `gx` opening nothing on a relative link to a file outside `assets/`, such as `[plan](../notes/plan.txt)`, unless Neovim started in the graph's folder (#2101)

## [0.0.266](https://github.com/codekiln/logseq-gardener/compare/v0.0.265...v0.0.266) - 2026-12-30

- Added `\L` and `:Lsg linked` to open a page's linked references in a split below it, each block with its children, and save your edits to each page with `:w` (#2090)

## [0.0.265](https://github.com/codekiln/logseq-gardener/compare/v0.0.264...v0.0.265) - 2026-12-30

- Fixed `lsg publish` titling a page with a file differently from the Logseq app, when a later file in the same batch of the app's first load writes its name in another letter case (#2079)
- Fixed `lsg publish` spelling an alias name that has no page of its own differently from the Logseq app (#2079)

## [0.0.264](https://github.com/codekiln/logseq-gardener/compare/v0.0.263...v0.0.264) - 2026-12-30

- Fixed `[[` completion, the `{{namespace}}` hover and advanced queries spelling a page that no file holds differently from the Logseq app, when files in one batch of the app's first load write it in several letter cases (#2063)
- Fixed `lsg publish` titling a reference-only page or generated namespace page differently from the Logseq app in the same case (#2063)

## [0.0.263](https://github.com/codekiln/logseq-gardener/compare/v0.0.262...v0.0.263) - 2026-12-30

- Fixed an embed in Neovim showing a `{{query}}` or `#+BEGIN_QUERY` from the embedded block or page as its source line, with no results. The embed now shows the query's results under its line, as Logseq does. (#2057)

## [0.0.262](https://github.com/codekiln/logseq-gardener/compare/v0.0.261...v0.0.262) - 2026-12-30

- Improved the `ambiguous selected title or route` error to list every file that shares the title (#2018)
- Fixed `lsg publish --include-all` failing when two files outside `pages/` and `journals/` share a title, such as two `README.md` files: like Logseq, it keeps the file Logseq reads first and reports the other (#2018)
- Fixed `[[README]]` in Neovim leading to either of two `README.md` files outside `pages/`: it now leads to the file Logseq keeps (#2018)

## [0.0.261](https://github.com/codekiln/logseq-gardener/compare/v0.0.260...v0.0.261) - 2026-12-30

- Fixed a failed release check publishing a release with no archives, which left `mise use -g github:codekiln/logseq-gardener` with nothing to install (#2054)

## [0.0.260](https://github.com/codekiln/logseq-gardener/compare/v0.0.259...v0.0.260) - 2026-12-30

- Fixed `lsg publish` showing a `{{query}}` or `#+BEGIN_QUERY` inside an embedded block or page as literal text, with a warning. The embed now shows the query's results, as Logseq does. (#2036)

## [0.0.259](https://github.com/codekiln/logseq-gardener/compare/v0.0.258...v0.0.259) - 2026-12-30

- Added `lsg lsp --alone` to serve one editor in its own process, as `lsg lsp` did before (#1981)
- Made every Neovim on a garden share one `lsg lsp`, so a second Neovim answers in under half a second instead of reading the garden again, and the garden is held in memory once (#1981)
- Made the Neovim plugin start `lsg lsp` again for your open pages when the shared server ends unexpectedly (#1981)
- Fixed v0.0.257 and v0.0.258 being published with no archives to install; this release has them again (#2043)
- Fixed `:Lsg episode pause` sometimes being undone when it came right after `<localleader>e` moved the player (#2043)
- Fixed `[[` completion and the `{{namespace}}` hover spelling a namespace parent that no file holds differently from Logseq, such as `Rulesync/Skill` for Logseq's `rulesync/Skill` (#2039)
- Fixed advanced queries returning a lower-cased `:block/original-name` for a page that no file holds (#2039)
- Fixed `lsg publish` titling a generated namespace page differently from Logseq when files write the parent in several letter cases (#2039)

## [0.0.258](https://github.com/codekiln/logseq-gardener/compare/v0.0.257...v0.0.258) - 2026-12-30

- Fixed `lsg publish` showing `{{cards}}` and `{{query}}` as literal text, with a warning, when the block appears in a query's results. A deck now shows as a deck, and a query shows as `{{query …}}` code, as Logseq shows it (#2032)

## [0.0.257](https://github.com/codekiln/logseq-gardener/compare/v0.0.256...v0.0.257) - 2026-12-30

- Added `<localleader>e` and `:Lsg episode` to play a podcast episode in mpv from the timestamp under the cursor, in a garden that turns on `:podcast-episode` (#1964)

## [0.0.256](https://github.com/codekiln/logseq-gardener/compare/v0.0.255...v0.0.256) - 2026-12-30

- Added `--include-tag TAG` to `lsg publish`, to publish the pages that carry a tag wherever they sit, in any letter case or through the tag page's aliases (#2021)

## [0.0.255](https://github.com/codekiln/logseq-gardener/compare/v0.0.254...v0.0.255) - 2026-12-30

- Added `lsg preview --alone` to serve the garden in its own process (#1982)
- Made every Neovim previewing one garden share one `lsg preview` server, so a second Neovim's `\v` opens its page without preparing the garden again (#1982)

## [0.0.254](https://github.com/codekiln/logseq-gardener/compare/v0.0.253...v0.0.254) - 2026-12-30

- Fixed `lsg publish` showing `{{query}}` and `#+BEGIN_QUERY` as literal text, with a warning, when the query's block appears in a page's linked or unlinked references (#2017)

## [0.0.253](https://github.com/codekiln/logseq-gardener/compare/v0.0.252...v0.0.253) - 2026-12-30

- No changes for people who use `lsg`; the developers changed only how `lsg` is built and tested

## [0.0.252](https://github.com/codekiln/logseq-gardener/compare/v0.0.251...v0.0.252) - 2026-12-30

- Added redirects from each page alias's address with `lsg publish --readable-urls --redirect-old-urls`, so a renamed page that keeps its old name as an alias keeps its old URL (#2007)

## [0.0.251](https://github.com/codekiln/logseq-gardener/compare/v0.0.250...v0.0.251) - 2026-12-30

- Fixed `lsg publish` showing `{{cards}}` as literal text, with a warning, when the deck's block appears in a page's linked references (#1994)

## [0.0.250](https://github.com/codekiln/logseq-gardener/compare/v0.0.249...v0.0.250) - 2026-12-30

- Fixed `:Lsg tutorial` from a lesson opening the next lesson in your page's window when Neovim's data folder is reached through a symbolic link, as on macOS (#1997)

## [0.0.249](https://github.com/codekiln/logseq-gardener/compare/v0.0.248...v0.0.249) - 2026-12-30

- Changed every keymap description the Neovim plugin sets to start with `Logseq`, so typing `logseq` in `<Space>sk` lists all of logseq-gardener's keymaps and nothing else (#1991)
- Reduced the memory `lsg lsp` keeps after a large rename, such as from 415 MB to 290 MB on Linux on a garden of 11,500 pages (#1989)
- Reduced the memory `lsg lsp` keeps for `[[` completion (#1989)

## [0.0.248](https://github.com/codekiln/logseq-gardener/compare/v0.0.247...v0.0.248) - 2026-12-30

- Changed `:Lsg status` to open a window that shows the whole graph folder and stays until you press `q`, instead of a notification that cut a long path off (#1988)

## [0.0.247](https://github.com/codekiln/logseq-gardener/compare/v0.0.246...v0.0.247) - 2026-12-30

- Changed `:Lsg tutorial` with a lesson number, run in a lesson kept with `'winfixbuf'`, to open the lesson in that window (#1983)
- Changed a click on a link in a window with `'winfixbuf'` to open the page in another window, where it used to do nothing (#1983)
- Fixed `\jj`, `:Lsg page` and the other commands that open a page failing with `E1513` in a window with `'winfixbuf'`, such as a book lesson kept beside your page; the page now opens in another window (#1983)

## [0.0.246](https://github.com/codekiln/logseq-gardener/compare/v0.0.245...v0.0.246) - 2026-12-30

- Fixed the `((` menu in LazyVim leaving a reference to an id no block holds when you moved through it with `<C-n>` and the menu closed before you picked a block (#1970)
- Fixed `lsg preview` and `lsg lsp` on macOS missing a second save made within one second of the first (#1976)

## [0.0.245](https://github.com/codekiln/logseq-gardener/compare/v0.0.244...v0.0.245) - 2026-12-30

- Improved `lsg preview` so a page you save in Neovim reloads in the browser in milliseconds instead of seconds (#1950)
- Improved `lsg preview` so an open page reloads only when what it shows changes (#1950)
- Reduced the memory `lsg lsp` keeps after it shows a page with a query or a page graph, such as from 590 MB to 410 MB with a query page open on a garden of 11,500 pages (#1973)
- Fixed a character typed after a lone `-` inside a code fence getting a space before it, which turned a YAML list item `-x` into `- x` (#1966)

## [0.0.244](https://github.com/codekiln/logseq-gardener/compare/v0.0.243...v0.0.244) - 2026-12-30

- Added a `:checkhealth lsg` warning when one Neovim runs two `lsg lsp` servers for the same garden, with the command that stops the extra one (#1962)
- Fixed the first character typed into a new page, and the first `[[` menu after it, lagging on a large garden (#1949)

## [0.0.243](https://github.com/codekiln/logseq-gardener/compare/v0.0.242...v0.0.243) - 2026-12-30

- Fixed the live web view missing an edit you made just as the browser opened the page (#1952)

## [0.0.242](https://github.com/codekiln/logseq-gardener/compare/v0.0.241...v0.0.242) - 2026-12-30

- Added completion, hover and a hint for `maturity::` values in a garden that turns on `:page-maturity` (#1893)
- Added the page's stage after its title on Neovim's top line in a garden that turns on `:page-maturity` (#1893)
- Added the plugins that `:lsg/plugins` turns on to `:checkhealth lsg` (#1893)
- Made one `:lsg/plugins` entry turn a plugin on in `lsg lsp` and Neovim as well as the published site (#1893)
- Made `lsg lsp` keep running and show a warning when `:lsg/plugins` names a plugin it does not ship (#1893)

## [0.0.241](https://github.com/codekiln/logseq-gardener/compare/v0.0.240...v0.0.241) - 2026-12-30

- Added the `check-page-names` GitHub Action, so a garden's CI fails a pull request that adds a page whose file name has a space or a `%` escape (#1946)
- Reduced the memory `lsg lsp` uses on a large garden, such as from 490 MB to 280 MB on a garden of 11,500 pages (#1938)

## [0.0.240](https://github.com/codekiln/logseq-gardener/compare/v0.0.239...v0.0.240) - 2026-12-30

- Added `<localleader>V` and `:Lsg live` to open a live web view of the current page that redraws as you type in Neovim and sends edits from the browser back to the buffer (#1925)

## [0.0.239](https://github.com/codekiln/logseq-gardener/compare/v0.0.238...v0.0.239) - 2026-12-30

- Added a log of each time Neovim stops for a second or more while you type in a Logseq page, listed by `:checkhealth lsg`, so a freeze leaves evidence (#1928)

## [0.0.238](https://github.com/codekiln/logseq-gardener/compare/v0.0.237...v0.0.238) - 2026-12-29

- Added `:block/created-at` and `:block/updated-at` to Datalog queries in `gr`, `\jn` and the view under a query block, read from a block's `created-at::` and `updated-at::` properties (#1922)
- Added the millisecond inputs, such as `:right-now-ms`, `:today-start` and `:-1w-ms`, to Datalog queries, as times in your time zone (#1922)
- Fixed a `:result-transform` that reads `:block/parent`, `:block/scheduled` or `:block/deadline` failing to run (#1922)

## [0.0.237](https://github.com/codekiln/logseq-gardener/compare/v0.0.236...v0.0.237) - 2026-12-29

- Added Datalog queries that find values or counts, such as `:find ?name` and `:find (count ?b)`, to `gr`, `\jn` and the view under a query block (#1897)
- Added `:block/parent` and the `:current-block` and `:parent-block` inputs to Datalog queries (#1897)
- Fixed messages from `lsg lsp`, such as why a query could not run, never showing in LazyVim (#1897)

## [0.0.236](https://github.com/codekiln/logseq-gardener/compare/v0.0.235...v0.0.236) - 2026-12-29

- Added linked images drawn at the width Logseq saved after the link, such as `{:height 331, :width 397}`, in kitty and Ghostty (#1882)
- Added `\+`, `\-` and `\=` to grow, shrink or reset the image under the cursor, and `:Lsg resize`, which write the size as Logseq does when you drag an image's edge (#1882)

## [0.0.235](https://github.com/codekiln/logseq-gardener/compare/v0.0.234...v0.0.235) - 2026-12-29

- Added `gx` on a PDF highlight from an `hls__` page, or on a reference to one, to open the PDF at the highlight's page in your PDF reader (#1885)
- Added the `pdf_reader` option to name the command that opens a PDF at a page (#1885)
- Fixed adding the same file to `assets/` twice within one millisecond failing with `File exists`; the second copy now gets the next free name (#1902)

## [0.0.234](https://github.com/codekiln/logseq-gardener/compare/v0.0.233...v0.0.234) - 2026-12-29

- Added `\R` and `:Lsg recent` to pick one of the last 15 pages you opened in a graph, by title, as Logseq's Recent list does (#1872)
- Added `:block/scheduled`, `:block/deadline`, `:block/tags` and `:block/namespace` to advanced queries, so `gr` and `\jn` list the results of Logseq's "next 7 days' deadline or schedule" example and of `(page-tags ?p #{"book"})`, `(all-page-tags ?p)` and `(namespace ?p "project")` (#1886)
- Added `\k` and `:Lsg blocks` to search the text of every block in a picker, as Logseq's `mod+k` does: each block shows with your words highlighted and its page and parent blocks, and Enter opens the page at the block (#1877)
- Fixed the start screen's recent pages showing a journal as `journals/2026_01_02` instead of its date (#1872)
- Fixed `{{query (page-tags …)}}` reading a page's first `tags::` line where Logseq reads the last (#1886)

## [0.0.233](https://github.com/codekiln/logseq-gardener/compare/v0.0.232...v0.0.233) - 2026-12-29

- Changed block references in LazyVim to show the block's text in place of `((uuid))`, as Logseq does; the line the cursor is on still shows the id (#1875)

## [0.0.232](https://github.com/codekiln/logseq-gardener/compare/v0.0.231...v0.0.232) - 2026-12-29

- Added `:Lsg asset <path>` and `\U` to copy any file into `assets/` and link it, as Logseq's Upload an asset does (#1870)
- Added dropping a file on the terminal in Normal mode, which copies it into `assets/` and links it (#1870)
- Added `or`, `not`, `or-join`, `not-join` and rules to advanced queries, so `gr` and `\jn` list the results of a query such as `(task ?b #{"TODO"})` or one with `:rules` (#1866)
- Fixed `gr` saying the published site doesn't support a query form when `lsg` doesn't run it yet (#1866)

## [0.0.231](https://github.com/codekiln/logseq-gardener/compare/v0.0.230...v0.0.231) - 2026-12-29

- Added `<localleader>qe` and `:Lsg query edit` to edit a query's results in a buffer of their own, where `:w` saves each changed block to its page (#1850)
- Fixed a line with a block reference breaking early in LazyVim, inside the reference's id, when the reference's grey text didn't fit in the row (#1854)

## [0.0.230](https://github.com/codekiln/logseq-gardener/compare/v0.0.229...v0.0.230) - 2026-12-29

- Added Logseq's `Summary:` block under a `{{cards}}` deck when you finish a review you opened from the deck's line with `\f` (#1857)
- Fixed the published Page graph card leaving out the journals a page names, and showing "This page has no page graph." on a journal page, when the page was too large for its own graph file (#1863)

## [0.0.229](https://github.com/codekiln/logseq-gardener/compare/v0.0.228...v0.0.229) - 2026-12-29

- Added running an advanced Datalog query over blocks: `gr` in a `#+BEGIN_QUERY` block lists the tasks or other blocks it finds, with `:inputs` such as `:today` and `:-14d`, and the results show under the query (#1831)
- Fixed `\jn` showing "lsg can't run this query yet" for a default query over blocks, including a changed NOW or NEXT (#1831)
- Fixed a `/` command chosen right after `Tab` or `Shift-Tab` keeping its `/` or eating the space after the bullet when the keys were typed without a pause (#1836)

## [0.0.228](https://github.com/codekiln/logseq-gardener/compare/v0.0.227...v0.0.228) - 2026-12-29

- Added `P` in the flashcard review to preview every card of a deck, with `n` for the next card and `R` to reset a card's schedule (#1839)
- Added `S` in the flashcard review to shuffle the cards still to come (#1839)
- Added a `:checkhealth lsg` warning on Neovim 0.12, which breaks a line early when the line has a Markdown link with a hidden address (#1842)
- Fixed the flashcard review failing on a card whose question holds a character such as `—` before its `#card` tag (#1839)
- Fixed the published Page graph card showing, on a journal page, the journals that name it while `Show Journals` is off (#1848)

## [0.0.227](https://github.com/codekiln/logseq-gardener/compare/v0.0.226...v0.0.227) - 2026-12-29

- Added tables for query results: a query whose block has `query-table:: true`, and a query for pages, show Logseq's columns and sort under the query (#1837)
- Added `\qt` to switch a query between a table and a list, `\qs` to sort its table by a column, and `\qp` to show or hide a column, each writing the property Logseq writes (#1837)
- Added linked images such as `![photo](../assets/photo.png)`, drawn under their links in a Logseq page and in the Journals view, through snacks.nvim's image module, in a terminal that draws images (#1829)
- Added the `images` option to turn that off, and an images check in `:checkhealth lsg` (#1829)
- Fixed `gr` showing an "unsupported" warning on a query with `(between created-at …)` or `(between last-modified-at …)`: it now matches what Logseq 0.10.15 matches, which is no block (#1823)
- Fixed a published page showing `Query failed:` for `(between created-at …)`: the query box is now empty, as on Logseq's published site (#1823)

## [0.0.226](https://github.com/codekiln/logseq-gardener/compare/v0.0.225...v0.0.226) - 2026-12-29

- Added the results of each `{{query}}` and `#+BEGIN_QUERY` under the query, grouped by page with a count, as Logseq shows them; `<leader>uQ` hides them (#1812)
- Added `<CR>` on a query's line to pick one of its results and open its page at that block (#1812)
- Added `Cards` and `Cloze` to the `/` menu, which write `{{cards }}` and `{{cloze }}` as Logseq does (#1815)
- Made `<localleader>f` on a `{{cards}}` block review that block's deck directly, as a click on the block does in Logseq (#1815)

## [0.0.225](https://github.com/codekiln/logseq-gardener/compare/v0.0.224...v0.0.225) - 2026-12-29

- Added completion of query filters, such as `task`, `property` and `between`, and their values inside `{{query (`, as Logseq's query builder lists them (#1821)
- Fixed a line with a page link breaking early in LazyVim, or getting an empty row under it, since `<Space>u[` arrived (#1811)

## [0.0.224](https://github.com/codekiln/logseq-gardener/compare/v0.0.223...v0.0.224) - 2026-12-29

- Added `\~` and `:Lsg home` to open the page `:default-home` names in `logseq/config.edn`, or the Journals view, with its `:sidebar` pages in a column on the right, as Logseq's `g h` does (#1798)
- Added `h` to the garden's start screen and `start_screen = "home"` to open the home page when Neovim starts in a graph (#1798)
- Added `\o` and `:Lsg open` to open the page's file in the app your system uses for it, as Logseq's `mod+d mod+a` does (#1804)
- Added `\O` and `:Lsg open folder` to show the page's file in its folder, as Logseq's `mod+d mod+i` does (#1804)
- Added `\yf` and `:Lsg path` to copy the full path of the page's file (#1804)

## [0.0.223](https://github.com/codekiln/logseq-gardener/compare/v0.0.222...v0.0.223) - 2026-12-29

- Fixed a page opening with its `collapsed:: true` blocks unfolded when you open a picker, such as `<Space>sk` or `\p`, while the page is still loading (#1803)
- Fixed the Journals view (`\ja`) showing `>` before a nested block where a page shows LazyVim's indent guide `│` (#1793)

## [0.0.222](https://github.com/codekiln/logseq-gardener/compare/v0.0.221...v0.0.222) - 2026-12-29

- Added `\F` to list the favorite pages from `:favorites` in `logseq/config.edn` and open one, with a first row that adds or removes the page you're on, as Logseq's Favorites and `mod+shift+f` do (#1795)

## [0.0.221](https://github.com/codekiln/logseq-gardener/compare/v0.0.220...v0.0.221) - 2026-12-29

- Added `K`, `gd` and `gr` on a link in the Journals view (`\ja`), which now work as they do in a page; `<CR>` still opens the line's journal or page (#1792)
- Added `<leader>u[` to hide or show the `[[` and `]]` around page links, as Logseq's `mod+c mod+b` does, and `show_brackets` in `setup()` (#1783)
- Added support for `:ui/show-brackets? false` in `logseq/config.edn`, which starts a graph with the brackets hidden (#1783)
- Changed page links in LazyVim with render-markdown.nvim to show their brackets and no link icon, as Logseq shows them (#1783)

## [0.0.220](https://github.com/codekiln/logseq-gardener/compare/v0.0.219...v0.0.220) - 2026-12-29

- Added `\n` and `:Lsg number`, which number each selected block or take the numbers away, as Logseq's `t n` does (#1787)
- Fixed `/Number list` leaving a stray carriage return, or mixing line endings, in a page saved with Windows line endings (#1787)

## [0.0.219](https://github.com/codekiln/logseq-gardener/compare/v0.0.218...v0.0.219) - 2026-12-29

- Added `\g` to list the pages a page links to and the pages that link to it, as Logseq's Page graph shows them, and `\G` to include the journals that link to it (#1766)
- Improved `lsg preview` and `\v` to open the graph view at once after an edit that adds no link, or after the preview restarts, by keeping the layout in your cache folder (#1777)

## [0.0.218](https://github.com/codekiln/logseq-gardener/compare/v0.0.217...v0.0.218) - 2026-12-29

- Added a step to lesson 05 of the LazyVim Logseq book that writes the day's notes in the Journals view (#1769)
- Fixed `o` in the Journals view (`\ja`) adding a broken line to the last block of a journal instead of starting a new block (#1769)
- Fixed `[[` completion, hover, go to definition and references missing pages whose file is outside `pages/` and `journals/`, such as a README in a tooling folder or a Markdown report under `assets/`, which Logseq shows as pages (#1778)

## [0.0.217](https://github.com/codekiln/logseq-gardener/compare/v0.0.216...v0.0.217) - 2026-12-29

- Added Enter adding a line to the block and Shift+Enter starting a new block while document mode (`<Space>uO`) is on, as in Logseq; `:shortcut/doc-mode-enter-for-new-block? true` in `logseq/config.edn` keeps Enter starting a block (#1781)

## [0.0.216](https://github.com/codekiln/logseq-gardener/compare/v0.0.215...v0.0.216) - 2026-12-29

- Added `<leader>uO` and the `document_mode` setting to hide each block's bullet so a page reads as prose, as Logseq's document mode (`t d`) does; the cursor's line and a closed fold keep their bullets, and Zen can turn it on with `toggles = { lsg_document_mode = true }` (#1774)

## [0.0.215](https://github.com/codekiln/logseq-gardener/compare/v0.0.214...v0.0.215) - 2026-12-29

- Improved `\ja`: each linked reference shows the whole block that names the day, with its children and a line of its parent blocks, as Logseq does (#1755)

## [0.0.214](https://github.com/codekiln/logseq-gardener/compare/v0.0.213...v0.0.214) - 2026-12-29

- Added a line in `\jn`'s list for each default query `lsg` can't run yet, saying why (#1753)
- Changed `\jn` to list the queries your graph's `:default-queries` puts below today's journal, each under its own title, instead of always Logseq's built-in NOW and NEXT (#1753)
- Fixed `[[` completion leaving out a page whose whole name you typed when the name has slashes, underscores or punctuation, such as `19/9/4` or `)` (#1763)

## [0.0.213](https://github.com/codekiln/logseq-gardener/compare/v0.0.212...v0.0.213) - 2026-12-29

- Added writing in the Journals view: type under any journal that `\ja` shows, and `:w` saves each journal you changed to its own file (#1754)

## [0.0.212](https://github.com/codekiln/logseq-gardener/compare/v0.0.211...v0.0.212) - 2026-12-29

- Fixed page links after a `#+BEGIN_QUERY` written in inline code, mid-line or in a code fence being left out of linked references and completion (#1751)
- Fixed `gr` and hover treating a `{{query}}`, `{{namespace}}` or `#+BEGIN_QUERY` written in code as a query (#1751)
- Fixed a release sometimes leaving out the notes of a pull request that merged just before it (#1747)

## [0.0.211](https://github.com/codekiln/logseq-gardener/compare/v0.0.210...v0.0.211) - 2026-12-29

- No changes for people who use `lsg`; the developers changed only how `lsg` is built and tested

## [0.0.210](https://github.com/codekiln/logseq-gardener/compare/v0.0.209...v0.0.210) - 2026-12-29

- Added a garden section to LazyVim's start screen when Neovim opens in a Logseq garden: `t` opens today's journal, `a` lists all pages, `F` reviews flashcards, `b` opens the book, and numbers reopen the garden's recent pages (#1726)

## [0.0.209](https://github.com/codekiln/logseq-gardener/compare/v0.0.208...v0.0.209) - 2026-12-29

- No changes for people who use `lsg`; the developers changed only how `lsg` is built and tested

## [0.0.208](https://github.com/codekiln/logseq-gardener/compare/v0.0.207...v0.0.208) - 2026-12-29

- Added `<leader>uW` and the `block_gaps` setting to draw an empty line between Logseq blocks, as Logseq's own view spaces them, without changing the file; Zen can turn it on with `toggles = { lsg_block_gaps = true }` (#1713)

## [0.0.207](https://github.com/codekiln/logseq-gardener/compare/v0.0.206...v0.0.207) - 2026-12-29

- Added the embedded page's title and blocks under each `{{embed [[Page]]}}` in Neovim, as Logseq shows a page embed in place; `<leader>uM` hides and shows them with block embeds (#1699)

## [0.0.206](https://github.com/codekiln/logseq-gardener/compare/v0.0.205...v0.0.206) - 2026-12-29

- Added support for `:pages-directory` and `:journals-directory` in `logseq/config.edn`: `lsg` reads pages and journals from those folders, and `\jj` and new pages create their files there (#1663)
- Fixed folded blocks in LazyVim losing their first letters under the indent guides and the bullet: a closed fold now keeps its block's indent (#1707)
- Fixed release notes leaving out pull requests that merged while GitHub held back the run that tags the release (#1703)

## [0.0.205](https://github.com/codekiln/logseq-gardener/compare/v0.0.204...v0.0.205) - 2026-12-29

- Added `:Lsg search 2026-12` to search the text of a month, a year or a span of journals (#1684)
- Added `\/` on a journal to search its month, with `1\/` for its year and `2\/` for every journal (#1684)
- Improved `:checkhealth lsg` to say which `lsg` the plugin runs and where it came from (#1669)
- Changed the Neovim plugin to download and run the `lsg` of its own release, so `:Lazy` then `U` updates the plugin and `lsg` together; set `cmd = { "lsg", "lsp" }` to keep running the `lsg` on your `PATH` (#1669)

## [0.0.204](https://github.com/codekiln/logseq-gardener/compare/v0.0.203...v0.0.204) - 2026-12-29

- Added `\ja` and `:Lsg journals` to read today's journal and the ones before it one after another, each with its linked references, as Logseq's Journals view shows them (#1654)
- Fixed a release sometimes coming out without its `dist-manifest.json` (#1661)

## [0.0.203](https://github.com/codekiln/logseq-gardener/compare/v0.0.202...v0.0.203) - 2026-12-29

- Added a count above each block that other blocks reference, such as `2 references`, and `<Space>cc` on the block lists the references in the quickfix list (#1649)
- Changed `K`'s reference count on a block to count the blocks that reference it, as Logseq does (#1649)
- Fixed the `((` menu offering the block you type in, when it has an `id::`, and the blocks above it, which Logseq leaves out (#1656)

## [0.0.202](https://github.com/codekiln/logseq-gardener/compare/v0.0.201...v0.0.202) - 2026-12-29

- Fixed a fold that a `/` search, `u` or a jump opened losing its `collapsed:: true` the next time a fold key or a fold-column click changed another block (#1665)

## [0.0.201](https://github.com/codekiln/logseq-gardener/compare/v0.0.200...v0.0.201) - 2026-12-28

- Added the embedded block and its children under each `{{embed ((uuid))}}` in Neovim, as Logseq shows a block embed in place; `<leader>uM` hides and shows them (#1647)

## [0.0.200](https://github.com/codekiln/logseq-gardener/compare/v0.0.199...v0.0.200) - 2026-12-28

- Added `\jn` and `:Lsg now` to list the tasks of Logseq's NOW and NEXT lists, which Logseq shows below today's journal, in the quickfix list (#1626)
- Added the whole selected block to the window beside the `((` menu, so blocks that start with the same words can be told apart (#1644)
- Added putting a URL over selected text with `p`, `P` or the terminal's paste, which makes the text a Markdown link, as Logseq's paste does (#1628)
- Improved the `((` menu to find a block by words on any of its lines, as Logseq does, leaving out the properties Logseq hides (#1644)

## [0.0.199](https://github.com/codekiln/logseq-gardener/compare/v0.0.198...v0.0.199) - 2026-12-28

- Added `\js` and `:Lsg scheduled` to list the tasks scheduled or due in the coming days in the quickfix list, as Logseq's list on today's journal does (#1612)

## [0.0.198](https://github.com/codekiln/logseq-gardener/compare/v0.0.197...v0.0.198) - 2026-12-28

- Fixed `\P` freezing Neovim and leaving out the namespace when pressed soon after opening a page in a large garden (#1621)
- Fixed completion after `:Lsg page ` freezing Neovim with no explanation while `lsg` is still reading a large garden: it now says the garden is still being read (#1621)

## [0.0.197](https://github.com/codekiln/logseq-gardener/compare/v0.0.196...v0.0.197) - 2026-12-28

- Fixed letters typed after `[[` showing up late, and the menu narrowing late, on a Logseq graph with many pages (#1631)

## [0.0.196](https://github.com/codekiln/logseq-gardener/compare/v0.0.195...v0.0.196) - 2026-12-28

- Added page names in place of file paths in LazyVim's pickers and the quickfix list on a Logseq garden, such as the rows of `gr`, with the file's path in the preview's title; `<leader>uR` or `picker_names = false` turns them off (#1623)

## [0.0.195](https://github.com/codekiln/logseq-gardener/compare/v0.0.194...v0.0.195) - 2026-12-28

- Fixed opening a garden page in Neovim raising an assertion in `vim.fs.abspath` after Neovim's working folder had been deleted (#1618)

## [0.0.194](https://github.com/codekiln/logseq-gardener/compare/v0.0.193...v0.0.194) - 2026-12-28

- Made `\d` keep a repeating task open and move its date forward, as Logseq's checkbox does (#1606)

## [0.0.193](https://github.com/codekiln/logseq-gardener/compare/v0.0.192...v0.0.193) - 2026-12-28

- Added `\m` and `:Lsg move` to move a block with its children, or the selected blocks, to another page or a new one (#1583)
- Merge commit '89d3e607392d601f798859aa435f0841f24abfd6' into ghpr-1611-return-flight-rhetoric

## [0.0.192](https://github.com/codekiln/logseq-gardener/compare/v0.0.191...v0.0.192) - 2026-12-28

- Added `\T` and `:Lsg switch` to put a started task back to `TODO` or `LATER`, or start it again, as a click on Logseq's marker switch does (#1596)
- Changed the How-To's sample custom key for today's journal from `\T` to `\J`, since `\T` is now a default (#1596)

## [0.0.191](https://github.com/codekiln/logseq-gardener/compare/v0.0.190...v0.0.191) - 2026-12-28

- Fixed the property key and value menus listing candidates in a different order from Logseq's menus (#1597)

## [0.0.190](https://github.com/codekiln/logseq-gardener/compare/v0.0.189...v0.0.190) - 2026-12-28

- Fixed new releases sometimes arriving hours late, or only after a manual rerun, because a macOS build waited for a GitHub runner (#1593)

## [0.0.189](https://github.com/codekiln/logseq-gardener/compare/v0.0.188...v0.0.189) - 2026-12-28

- Fixed blocks with `collapsed:: true` staying open when a picker was open as the page finished loading (#1588)

## [0.0.188](https://github.com/codekiln/logseq-gardener/compare/v0.0.187...v0.0.188) - 2026-12-28

- Added search to `lsg preview`: press Cmd-K or Ctrl-K, or click the search button, on a previewed page to find pages and blocks across the garden (#1584)

## [0.0.187](https://github.com/codekiln/logseq-gardener/compare/v0.0.186...v0.0.187) - 2026-12-28

- Fixed `lsg preview` holding every other page while it lays out the graph view the first time (#1581)

## [0.0.186](https://github.com/codekiln/logseq-gardener/compare/v0.0.185...v0.0.186) - 2026-12-27

- Fixed `Tab` after `:Lsg cards ` in LazyVim writing `All` instead of the first deck (#1578)

## [0.0.185](https://github.com/codekiln/logseq-gardener/compare/v0.0.184...v0.0.185) - 2026-12-27

- Fixed `:Lsg cards [[` and `Tab` leaving an extra `]]` in LazyVim, where mini.pairs closes the brackets (#1575)

## [0.0.184](https://github.com/codekiln/logseq-gardener/compare/v0.0.183...v0.0.184) - 2026-12-27

- Added the journals feed, All pages and the graph view to the browser preview, with the journals feed, or All pages in a garden without journals, at the preview's own address (#1565)
- Made a link in the browser preview that `\v` and `:Lsg preview` open lead to its page when the page has no file: a namespace, a page that only links, tags or property values name, or a journal you haven't written (#1565)

## [0.0.183](https://github.com/codekiln/logseq-gardener/compare/v0.0.182...v0.0.183) - 2026-12-26

- Added the page's full name on the window's top line in a Logseq garden; `<leader>uB` or `winbar = false` turns it off (#1511)
- Added `\yp` and `:Lsg name` to copy the current page's full name (#1511)
- Changed `\h` to list the page's parent and the pages directly under it, so you can walk a namespace up and down (#1511)

## [0.0.182](https://github.com/codekiln/logseq-gardener/compare/v0.0.181...v0.0.182) - 2026-12-24

- Fixed Enter and Tab no longer picking from blink.cmp's completion menu after Neovim reloads an open page, as it does when another program saves the page (#1557)

## [0.0.181](https://github.com/codekiln/logseq-gardener/compare/v0.0.180...v0.0.181) - 2026-12-23

- Fixed `lsg preview` never reloading a page when the garden sits inside a hidden folder, such as `~/.notes` (#1551)

## [0.0.180](https://github.com/codekiln/logseq-gardener/compare/v0.0.179...v0.0.180) - 2026-12-22

- Added `:help lsg`, with an entry for each `:Lsg` subcommand, key and setup option, such as `:help :Lsg-tutorial`, `:help lsg-\jj` and `:help lsg-option-fold` (#1541)

## [0.0.179](https://github.com/codekiln/logseq-gardener/compare/v0.0.178...v0.0.179) - 2026-12-22

- Added `:Lsg tutorial` to open the LazyVim Logseq book, or `:Lsg tutorial 05` for a lesson, from a copy you can fold and take notes in without blocking `:Lazy update` (#1537)
- Added a step to lesson 09 of the LazyVim Logseq book that reviews the book's own flashcards in Neovim with `\f` (#1537)

## [0.0.178](https://github.com/codekiln/logseq-gardener/compare/v0.0.177...v0.0.178) - 2026-12-22

- Added `\/` and `:Lsg search` to search the text of the current page and every page under it, or of any namespace you name; a count such as `1\/` searches one level up (#1516)

## [0.0.177](https://github.com/codekiln/logseq-gardener/compare/v0.0.176...v0.0.177) - 2026-12-22

- Added `\l` in visual mode to turn the selected text into a Markdown link, as Logseq's `mod+l` does: the text becomes the label, or a selected URL becomes the target (#1520)
- Added `:Lsg link`, which writes `[]()` at the cursor or makes a link from the last selection (#1520)

## [0.0.176](https://github.com/codekiln/logseq-gardener/compare/v0.0.175...v0.0.176) - 2026-12-22

- Added the referenced block's children to `K`'s hover on a block reference or embed, as Logseq's preview shows them (#1500)

## [0.0.175](https://github.com/codekiln/logseq-gardener/compare/v0.0.174...v0.0.175) - 2026-12-22

- No changes for people who use `lsg`; the developers changed only how `lsg` is built and tested

## [0.0.174](https://github.com/codekiln/logseq-gardener/compare/v0.0.173...v0.0.174) - 2026-12-22

- Added `\d` and `:Lsg done` to mark the task under the cursor `DONE` and open it again, as a click on Logseq's checkbox does; on a selection, `\d` finishes every open task (#1498)
- Changed the How-To's sample custom key for today's journal from `\d` to `\T`, since `\d` is now a default (#1498)

## [0.0.173](https://github.com/codekiln/logseq-gardener/compare/v0.0.172...v0.0.173) - 2026-12-22

- Added `\z` and `:Lsg zoom` to show only the block under the cursor and its children, as Logseq's bullet click and `Alt-Right` do, and `\Z` and `:Lsg zoom out` to zoom back out (#1489)

## [0.0.172](https://github.com/codekiln/logseq-gardener/compare/v0.0.171...v0.0.172) - 2026-12-22

- Added `\rt` to replace the block reference under the cursor with the block's text, and `\re` to replace it with an embed, as Logseq's `mod+shift+r` and its menu on a reference do, with `:Lsg replace text` and `:Lsg replace embed` from the command line (#1484)
- Added the code actions `Replace with text` and `Replace with embed` on a block reference to `lsg lsp`, so any editor's code action menu lists them (#1484)

## [0.0.171](https://github.com/codekiln/logseq-gardener/compare/v0.0.170...v0.0.171) - 2026-12-22

- Added `\H` to set a block's heading, or the heading of each block in a visual selection, with `2\H` for heading 2 and `:Lsg heading` from the command line (#1480)
- Added `\yr` and `\ye` in visual mode, which copy a reference or an embed for each selected block, as Logseq's "Copy block refs" does, so `vaO\yr` copies a block and its children (#1480)

## [0.0.170](https://github.com/codekiln/logseq-gardener/compare/v0.0.169...v0.0.170) - 2026-12-22

- Fixed `p` and `P` on a new empty block putting the text against the dash, which Logseq doesn't read as a block (#1474)

## [0.0.169](https://github.com/codekiln/logseq-gardener/compare/v0.0.168...v0.0.169) - 2026-12-22

- Made typing `key:: ` on a page's first block drop the `- `, so `gg`, `O` and `tags:: ` write a page property without `Ctrl-u`, as in Logseq (#1473)

## [0.0.168](https://github.com/codekiln/logseq-gardener/compare/v0.0.167...v0.0.168) - 2026-12-22

- Fixed the cursor leaving the link you split from when you close the split that `\s` opened (#1468)

## [0.0.167](https://github.com/codekiln/logseq-gardener/compare/v0.0.166...v0.0.167) - 2026-12-22

- Added `aO` and `iO` text objects for the Logseq block under the cursor, so `daO`, `yaO` and `vaO` delete, copy and select a block with its children, and `diO` deletes a block while keeping its children (#1461)

## [0.0.166](https://github.com/codekiln/logseq-gardener/compare/v0.0.165...v0.0.166) - 2026-12-22

- Fixed a click in the fold column, or on a line number in LazyVim, folding a block without writing `collapsed:: true`, so Logseq now shows the same folds (#1456)

## [0.0.165](https://github.com/codekiln/logseq-gardener/compare/v0.0.164...v0.0.165) - 2026-12-22

- Added table alignment on save in Logseq pages: ragged columns line up, and every other line stays as written, tabs included (#1438)
- Added `lsg fmt` to align the tables of a garden from the command line, and `lsg fmt --check` to list unaligned tables in a pre-commit hook or CI (#1438)
- Added `<leader>uP` to turn table alignment on save off and on in Logseq pages (#1438)
- Changed `<leader>cf` in a Logseq page to format with `lsg lsp` alone, so LazyVim's Markdown formatters no longer replace the page's tabs (#1438)

## [0.0.164](https://github.com/codekiln/logseq-gardener/compare/v0.0.163...v0.0.164) - 2026-12-22

- Added `\s` and `:Lsg split` to open the page or block under the cursor in a split to the right, as Logseq's right sidebar does, including a page with no file (#1452)
- Added Shift-click on a link to open it in a split, when the terminal passes Shift-click to Neovim (#1452)

## [0.0.163](https://github.com/codekiln/logseq-gardener/compare/v0.0.162...v0.0.163) - 2026-12-22

- Added `lsg preview`, which serves your garden's pages to a browser on this computer as `lsg publish` renders them, from the files on disk, and reloads an open page after a file changes (#1332)
- Added `\v` and `:Lsg preview` in Neovim, which open the current page in a browser as the published site shows it (#1332)

## [0.0.162](https://github.com/codekiln/logseq-gardener/compare/v0.0.161...v0.0.162) - 2026-12-22

- Added opening a `[[link]]`, tag, page in a property or `((block reference))` in Neovim by clicking it, as `gd` opens it. A click on plain text still only moves the cursor, a drag still selects text, and `keys = { link_click = false }` turns the click off (#1446)

## [0.0.161](https://github.com/codekiln/logseq-gardener/compare/v0.0.160...v0.0.161) - 2026-12-22

- Added `<localleader>f` and `:Lsg cards` to review a Logseq flashcard deck in Neovim, writing the same schedule Logseq Desktop writes (#1428)

## [0.0.160](https://github.com/codekiln/logseq-gardener/compare/v0.0.159...v0.0.160) - 2026-12-22

- Fixed the fold keys `zc`, `zo`, `za`, `zC`, `zO`, `zA`, `zM` and `zR` all showing the same description in `<leader>sk` and which-key's `z` popup. Each now says what it does, such as `Toggle folds recursively (writes collapsed::)` (#1367)

## [0.0.159](https://github.com/codekiln/logseq-gardener/compare/v0.0.158...v0.0.159) - 2026-12-21

- Fixed Neovim stopping at "Press ENTER" with an E490 error when a page with a collapsed block was read again (#1425)

## [0.0.158](https://github.com/codekiln/logseq-gardener/compare/v0.0.157...v0.0.158) - 2026-12-21

- Added `]r` and `[r` to step to the next or previous Logseq link in a page, landing with the whole link selected as `var` selects it (#1395)

## [0.0.157](https://github.com/codekiln/logseq-gardener/compare/v0.0.156...v0.0.157) - 2026-12-21

- No changes for people who use `lsg`; the developers changed only how `lsg` is built and tested

## [0.0.156](https://github.com/codekiln/logseq-gardener/compare/v0.0.155...v0.0.156) - 2026-12-21

- A few introductory remarks
- Side-note
- More human editing
- Namespaces
- Human edits to the intro tutorial

## [0.0.155](https://github.com/codekiln/logseq-gardener/compare/v0.0.154...v0.0.155) - 2026-12-20

- Added the `hide_word_sources` option, on by default, which keeps blink.cmp's Buffer source and other word sources out of Logseq pages (#1400)
- Fixed `:wall` saving a file holding only `-` for every journal day or page you opened without typing in it (#1391)
- Fixed Enter accepting a word from the completion menu instead of starting a new block in a Logseq page, when another file was open beside it (#1400)
- Fixed `[[` listing words from open files instead of page names in a Logseq page (#1400)

## [0.0.154](https://github.com/codekiln/logseq-gardener/compare/v0.0.153...v0.0.154) - 2026-12-20

- Changed published tasks to carry Logseq's classes, such as `done` and `cancelled`, so a garden's `logseq/custom.css` passed to `lsg publish --stylesheet` styles tasks on the site as it does in Logseq (#1360)
- Removed the site's `task-done` class; a stylesheet that targets it should target `.done`, `.canceled` and `.cancelled` (#1360)

## [0.0.153](https://github.com/codekiln/logseq-gardener/compare/v0.0.152...v0.0.153) - 2026-12-20

- Added `<leader>uX` to turn the line through finished tasks off and on, and `<leader>uH` to turn Logseq's highlights off and on, in a Logseq graph buffer (#1370)
- Added the snacks.nvim toggles `lsg_strikethrough`, `lsg_highlight` and `lsg_codelens`: list them in Zen mode's `toggles` table, and Zen sets each while you write and puts it back when Zen closes (#1370)
- Fixed `gx` on a link or image to a file in `assets/`, such as `[report](../assets/report.pdf)`, failing from the graph's folder; it now opens the file from any folder you started Neovim in (#1385)

## [0.0.152](https://github.com/codekiln/logseq-gardener/compare/v0.0.151...v0.0.152) - 2026-12-20

- Fixed a page in LazyVim showing a block with `collapsed:: true` open, both when the page opens and after an agent or another program saves it (#1365)
- Fixed a Logseq page folding by Markdown headings instead of by block after Neovim reads the file again in LazyVim (#1365)
- Fixed coming back to a page in the same window opening every fold (#1365)

## [0.0.151](https://github.com/codekiln/logseq-gardener/compare/v0.0.150...v0.0.151) - 2026-12-20

- Added `\i` and `:Lsg image` to paste the clipboard's image into `assets/` with the same file name and link Logseq writes (#1305)
- Added the Neovim option `strikethrough`: `require("lsg").setup({ strikethrough = false })` shows a `DONE`, `CANCELED` or `CANCELLED` task without a line through it (#1346)
- Added `Shift-Enter` in insert mode to add a line to the block you are typing in, lined up with its text, as Logseq does; `Alt-Enter` does the same in terminals that send Shift-Enter as Enter (#1342)
- Added the `ir` and `ar` text objects for the Logseq link under the cursor, so `yar` copies `[[Page]]`, `#tag` or `((id))` and `yir` copies the page name or block id inside it (#1316)
- Added `\yl` to copy the link under the cursor as a reference to paste in another block, `[[Page]]` for a page or tag and `((id))` for a block (#1316)
- Added `\l` to list what you can do with the link under the cursor, each entry with its own key, including creating a page that has no file (#1316)
- Renamed the which-key group at `\y` from `copy block` to `copy` (#1316)

## [0.0.150](https://github.com/codekiln/logseq-gardener/compare/v0.0.149...v0.0.150) - 2026-12-20

- Added `Tab` and `Shift-Tab` in normal mode to indent and outdent the block under the cursor with its children, as Logseq does on a selected block, and `.` to repeat the move on another block (#1299)
- Added `lsg rename OLD NEW`, which renames a page and every link, tag, embed and property value that names it on disk, with `--dry-run` to preview (#1274)
- Added a diagnostic in `lsg publish` for each page name that is not URL-safe, with a suggested name, when `logseq/config.edn` sets `:lsg/url-safe-page-names true` (#1275)
- Added `:lsg/redirects` in `logseq/config.edn`: with `--readable-urls --redirect-old-urls`, `lsg publish` writes a page at each listed old page name's address that opens the current page (#1276)
- Changed `Ctrl-i` in a Logseq page to indent the block in a terminal that sends `Ctrl-i` and `Tab` as the same key; in Ghostty, kitty, or tmux with `extended-keys on`, `Ctrl-i` still jumps forward (#1299)
- Changed the URL-safe rule in `lsg lsp` and `lsg publish` to flag every ASCII character a readable URL percent-encodes, such as `,`, `'` and `(` (#1275)

## [0.0.149](https://github.com/codekiln/logseq-gardener/compare/v0.0.148...v0.0.149) - 2026-12-20

- No changes for people who use `lsg`; the developers changed only how `lsg` is built and tested

## [0.0.148](https://github.com/codekiln/logseq-gardener/compare/v0.0.147...v0.0.148) - 2026-12-20

- Added the `page-maturity` plugin: turn it on with `:lsg/plugins [:page-maturity]` in `logseq/config.edn`, and a page with `maturity:: seedling`, `budding` or `evergreen` shows a Seedling, Budding or Evergreen label under its title on the published site (#1179)

## [0.0.147](https://github.com/codekiln/logseq-gardener/compare/v0.0.146...v0.0.147) - 2026-12-20

- Changed the changelog and the GitHub release notes to one list of plain bullets, each saying what changed for you and naming the key or command, in place of pull request titles (#1282)

## [0.0.146](https://github.com/codekiln/logseq-gardener/compare/v0.0.145...v0.0.146) - 2026-12-19

- Fixed `.` after `o` on a block with properties: the repeated block now opens after the properties, as `o` does (#1262)
- Fixed `2o` on a block with properties putting the second new block one level too deep (#1262)

## [0.0.145](https://github.com/codekiln/logseq-gardener/compare/v0.0.144...v0.0.145) - 2026-12-19

- Changed completion after `tags::` and `alias::` to list the values you already use for that key in your garden, as Logseq does; type `#` or `[[` in the value to choose from every page (#1257)

## [0.0.144](https://github.com/codekiln/logseq-gardener/compare/v0.0.143...v0.0.144) - 2026-12-19

- No changes for people who use `lsg`; the developers changed only how `lsg` is built and tested

## [0.0.143](https://github.com/codekiln/logseq-gardener/compare/v0.0.142...v0.0.143) - 2026-12-19

- Added TODO to the description of the `\t` task key, so a search for `todo` in LazyVim's keymap picker, `<leader>sk`, finds it (#1250)
- Fixed `o` and Enter on a block with `id::` or other properties opening the new block above those properties, which moved them to the new block and broke references to the old one (#1243)

## [0.0.142](https://github.com/codekiln/logseq-gardener/compare/v0.0.141...v0.0.142) - 2026-12-19

- No changes for people who use `lsg`; the developers changed only how `lsg` is built and tested

## [0.0.141](https://github.com/codekiln/logseq-gardener/compare/v0.0.140...v0.0.141) - 2026-12-19

- Changed `:Lsg page` with no name to leave `:Lsg page ` typed on the command line, so blink.cmp lists page names as you type one (#1228)

## [0.0.140](https://github.com/codekiln/logseq-gardener/compare/v0.0.139...v0.0.140) - 2026-12-19

- Fixed `o`, `O` and Enter on a block with children putting the new block between the block and its children; the new block is now the first child, as in Logseq (#1226)

## [0.0.139](https://github.com/codekiln/logseq-gardener/compare/v0.0.138...v0.0.139) - 2026-12-19

- Fixed `:Lsg page` completion in blink.cmp leaving out pages that match the whole typed name, such as `Person/Tiago Forte` for `Person/Tiago` (#1218)

## [0.0.138](https://github.com/codekiln/logseq-gardener/compare/v0.0.137...v0.0.138) - 2026-12-19

- No changes for people who use `lsg`; the developers changed only how `lsg` is built and tested

## [0.0.137](https://github.com/codekiln/logseq-gardener/compare/v0.0.136...v0.0.137) - 2026-12-19

- Changed `[[` completion, `lsg search` and the published site's search to rank page names as Logseq's `[[` menu does, so the alias `mise File Tasks` comes first for `[[mise file task` (#1215)

## [0.0.136](https://github.com/codekiln/logseq-gardener/compare/v0.0.135...v0.0.136) - 2026-12-18

### Fixed

- *(journeys)* type bracket-joined block words as separate words (#1186)

## [0.0.135](https://github.com/codekiln/logseq-gardener/compare/v0.0.134...v0.0.135) - 2026-12-18

### Fixed

- *(journeys)* collapse runs of spaces when the block journey compares text (#1180)

## [0.0.134](https://github.com/codekiln/logseq-gardener/compare/v0.0.133...v0.0.134) - 2026-12-18

### Added

- *(nvim)* write collapsed:: true when a fold key changes a block's fold (#1172)

## [0.0.133](https://github.com/codekiln/logseq-gardener/compare/v0.0.132...v0.0.133) - 2026-12-18

### Added

- *(nvim)* first playable session of the LazyVim Logseq book, and the plugin fixes it needed (#1162)

## [0.0.132](https://github.com/codekiln/logseq-gardener/compare/v0.0.131...v0.0.132) - 2026-12-16

### Added

- *(nvim)* keep Marksman and markdownlint out of Logseq graphs, and give each health warning its fix (#1150)

## [0.0.131](https://github.com/codekiln/logseq-gardener/compare/v0.0.130...v0.0.131) - 2026-12-16

### Added

- *(lsp)* ask before :Lsg page makes a page whose name is not URL-safe (#1139)

## [0.0.130](https://github.com/codekiln/logseq-gardener/compare/v0.0.129...v0.0.130) - 2026-12-16

### Added

- *(lsp)* warn about page names that are not URL-safe, and rename them (#960)

## [0.0.129](https://github.com/codekiln/logseq-gardener/compare/v0.0.128...v0.0.129) - 2026-12-16

### Added

- *(nvim)* open or create a page by its name with :Lsg page (#963)

## [0.0.128](https://github.com/codekiln/logseq-gardener/compare/v0.0.127...v0.0.128) - 2026-12-16

### Added

- *(nvim)* turn on Logseq's outline keys in a garden buffer (#1128)

## [0.0.127](https://github.com/codekiln/logseq-gardener/compare/v0.0.126...v0.0.127) - 2026-12-16

### Added

- *(nvim)* ship lsg as a Neovim plugin with :Lsg and default keys (#1127)

## [0.0.126](https://github.com/codekiln/logseq-gardener/compare/v0.0.125...v0.0.126) - 2026-12-16

### Fixed

- *(lsp)* find a block after (( by its words without punctuation, and add a block journey (#1118)

## [0.0.125](https://github.com/codekiln/logseq-gardener/compare/v0.0.124...v0.0.125) - 2026-12-15

### Added

- *(lsp)* count the pages under a namespace in a code lens on its page (#1113)

## [0.0.124](https://github.com/codekiln/logseq-gardener/compare/v0.0.123...v0.0.124) - 2026-12-15

### Added

- *(lsp)* let the journal replay ask Logseq's [[ menu about its completion misses (#1096)

## [0.0.123](https://github.com/codekiln/logseq-gardener/compare/v0.0.122...v0.0.123) - 2026-12-15

### Added

- *(parity)* read Logseq's [[ menu in the desktop app (#1091)

## [0.0.122](https://github.com/codekiln/logseq-gardener/compare/v0.0.121...v0.0.122) - 2026-12-15

### Fixed

- *(lsp)* read page links whose names hold an escape (#1083)
- *(lsp)* read a Markdown link to a file as a page link, and take no page from asset folders (#1079)

## [0.0.121](https://github.com/codekiln/logseq-gardener/compare/v0.0.120...v0.0.121) - 2026-12-15

### Added

- *(publish)* publish a page for each property key, as Logseq does (#1075)

## [0.0.120](https://github.com/codekiln/logseq-gardener/compare/v0.0.119...v0.0.120) - 2026-12-15

### Added

- *(publish)* list Hierarchy rows as Logseq does, with :lsg/hierarchy-rows :with-files for pages with a file (#1065)

## [0.0.119](https://github.com/codekiln/logseq-gardener/compare/v0.0.118...v0.0.119) - 2026-12-15

### Added

- *(lsp)* count property keys as references to their pages (#1057)

## [0.0.118](https://github.com/codekiln/logseq-gardener/compare/v0.0.117...v0.0.118) - 2026-12-15

### Added

- *(lsp)* show the pages under a page in its hover (#1052)

## [0.0.117](https://github.com/codekiln/logseq-gardener/compare/v0.0.116...v0.0.117) - 2026-12-15

### Added

- *(lsp)* offer Logseq's built-in pages in completion (#1036)

## [0.0.116](https://github.com/codekiln/logseq-gardener/compare/v0.0.115...v0.0.116) - 2026-12-14

### Added

- *(lsp)* offer the pages Logseq makes for property keys in completion (#1029)

## [0.0.115](https://github.com/codekiln/logseq-gardener/compare/v0.0.114...v0.0.115) - 2026-12-14

### Added

- *(parity)* check lsp completion against every page in Logseq's export (#1019)

## [0.0.114](https://github.com/codekiln/logseq-gardener/compare/v0.0.113...v0.0.114) - 2026-12-14

### Fixed

- *(lsp)* offer pages that only links, tags and property values name (#1010)

## [0.0.113](https://github.com/codekiln/logseq-gardener/compare/v0.0.112...v0.0.113) - 2026-12-06

### Added

- *(lsp)* list a page's unlinked references with :LsgUnlinked (#992)

## [0.0.112](https://github.com/codekiln/logseq-gardener/compare/v0.0.111...v0.0.112) - 2026-12-06

### Added

- *(lsp)* open the next or previous day's journal with ]j and [j (#987)

## [0.0.111](https://github.com/codekiln/logseq-gardener/compare/v0.0.110...v0.0.111) - 2026-12-06

### Added

- *(lsp)* fill new journals of today and later days with the journal template (#982)

## [0.0.110](https://github.com/codekiln/logseq-gardener/compare/v0.0.109...v0.0.110) - 2026-12-06

### Added

- *(lsp)* fill today's new journal with the default journal template (#977)

## [0.0.109](https://github.com/codekiln/logseq-gardener/compare/v0.0.108...v0.0.109) - 2026-12-06

### Added

- *(lsp)* insert a template with Logseq's /Template command (#972)

## [0.0.108](https://github.com/codekiln/logseq-gardener/compare/v0.0.107...v0.0.108) - 2026-12-05

### Added

- link favicons named by :lsg/favicon from every page (#966)

## [0.0.107](https://github.com/codekiln/logseq-gardener/compare/v0.0.106...v0.0.107) - 2026-12-05

### Added

- *(lsp)* clock in and out when a / command changes a task marker (#951)

## [0.0.106](https://github.com/codekiln/logseq-gardener/compare/v0.0.105...v0.0.106) - 2026-12-05

### Added

- *(lsp)* complete Logseq's /Number children command (#947)

## [0.0.105](https://github.com/codekiln/logseq-gardener/compare/v0.0.104...v0.0.105) - 2026-12-05

### Added

- *(lsp)* complete Logseq's /Code block and /Calculator commands (#942)

## [0.0.104](https://github.com/codekiln/logseq-gardener/compare/v0.0.103...v0.0.104) - 2026-12-05

### Added

- *(lsp)* complete Logseq's /Number list command (#936)

## [0.0.103](https://github.com/codekiln/logseq-gardener/compare/v0.0.102...v0.0.103) - 2026-12-05

### Added

- *(lsp)* complete Logseq's /Scheduled and /Deadline commands (#931)

## [0.0.102](https://github.com/codekiln/logseq-gardener/compare/v0.0.101...v0.0.102) - 2026-12-05

### Added

- *(lsp)* complete Logseq's / commands that change the block, such as /TODO, /A and /h2 (#926)

## [0.0.101](https://github.com/codekiln/logseq-gardener/compare/v0.0.100...v0.0.101) - 2026-12-05

### Added

- *(lsp)* complete Logseq's / commands, such as /Today and /Underline (#921)

## [0.0.100](https://github.com/codekiln/logseq-gardener/compare/v0.0.99...v0.0.100) - 2026-12-05

### Added

- *(lsp)* complete Logseq's < block commands, such as <query and <src (#917)

## [0.0.99](https://github.com/codekiln/logseq-gardener/compare/v0.0.98...v0.0.99) - 2026-12-05

### Added

- *(lsp)* open the page of a property key with gd and K (#911)

## [0.0.98](https://github.com/codekiln/logseq-gardener/compare/v0.0.97...v0.0.98) - 2026-12-05

### Added

- *(lsp)* link a YouTube timestamp to a video an embed shows (#907)

## [0.0.97](https://github.com/codekiln/logseq-gardener/compare/v0.0.96...v0.0.97) - 2026-12-04

### Added

- *(lsp)* list pages that only links name in a {{namespace}} hover (#901)

## [0.0.96](https://github.com/codekiln/logseq-gardener/compare/v0.0.95...v0.0.96) - 2026-12-04

### Added

- *(lsp)* list the pages of a {{namespace}} macro on hover and gr (#896)

## [0.0.95](https://github.com/codekiln/logseq-gardener/compare/v0.0.94...v0.0.95) - 2026-12-04

### Added

- *(lsp)* open a YouTube timestamp at its time with gx (#891)

## [0.0.94](https://github.com/codekiln/logseq-gardener/compare/v0.0.93...v0.0.94) - 2026-12-04

### Added

- *(lsp)* count names under :property/separated-by-commas keys in query matches (#885)

## [0.0.93](https://github.com/codekiln/logseq-gardener/compare/v0.0.92...v0.0.93) - 2026-12-04

### Added

- *(lsp)* read the keys in :property/separated-by-commas as page names (#881)

## [0.0.92](https://github.com/codekiln/logseq-gardener/compare/v0.0.91...v0.0.92) - 2026-12-04

### Added

- *(lsp)* fold Logseq drawers such as :LOGBOOK: (#875)

## [0.0.91](https://github.com/codekiln/logseq-gardener/compare/v0.0.90...v0.0.91) - 2026-12-04

### Added

- *(lsp)* dim Logseq drawers such as :LOGBOOK: (#870)

## [0.0.90](https://github.com/codekiln/logseq-gardener/compare/v0.0.89...v0.0.90) - 2026-12-04

### Added

- *(lsp)* colour the #+BEGIN_ and #+END_ lines of Logseq blocks (#866)

## [0.0.89](https://github.com/codekiln/logseq-gardener/compare/v0.0.88...v0.0.89) - 2026-12-04

### Added

- *(lsp)* colour open pages again when :block-hidden-properties changes (#860)

## [0.0.88](https://github.com/codekiln/logseq-gardener/compare/v0.0.87...v0.0.88) - 2026-12-04

### Added

- *(lsp)* dim the properties a garden hides with :block-hidden-properties (#855)

## [0.0.87](https://github.com/codekiln/logseq-gardener/compare/v0.0.86...v0.0.87) - 2026-12-04

### Added

- *(lsp)* dim the properties Logseq hides, such as id:: and collapsed:: (#850)

## [0.0.86](https://github.com/codekiln/logseq-gardener/compare/v0.0.85...v0.0.86) - 2026-12-04

### Added

- *(lsp)* colour Logseq macros such as {{query …}} (#845)

## [0.0.85](https://github.com/codekiln/logseq-gardener/compare/v0.0.84...v0.0.85) - 2026-12-04

### Added

- *(lsp)* colour highlighted text, ^^text^^ and ==text== (#835)

## [0.0.84](https://github.com/codekiln/logseq-gardener/compare/v0.0.83...v0.0.84) - 2026-12-04

### Added

- *(lsp)* strike through the first line of a finished task (#830)

## [0.0.83](https://github.com/codekiln/logseq-gardener/compare/v0.0.82...v0.0.83) - 2026-12-04

### Added

- *(lsp)* colour task markers and priorities with semantic tokens (#825)

## [0.0.82](https://github.com/codekiln/logseq-gardener/compare/v0.0.81...v0.0.82) - 2026-12-04

### Added

- *(lsp)* colour Logseq links, tags, block references and properties with semantic tokens (#820)

## [0.0.81](https://github.com/codekiln/logseq-gardener/compare/v0.0.80...v0.0.81) - 2026-12-04

### Added

- *(lsp)* highlight the places in a page that name the link under the cursor (#815)

## [0.0.80](https://github.com/codekiln/logseq-gardener/compare/v0.0.79...v0.0.80) - 2026-12-04

### Fixed

- *(offline)* leave no cache after Remove while a page is being saved (#810)

## [0.0.79](https://github.com/codekiln/logseq-gardener/compare/v0.0.78...v0.0.79) - 2026-12-04

### Added

- *(lsp)* hover on a planning date shows that day's journal (#805)

## [0.0.78](https://github.com/codekiln/logseq-gardener/compare/v0.0.77...v0.0.78) - 2026-12-04

### Added

- *(lsp)* find references on a planning date lists its day's references (#800)

## [0.0.77](https://github.com/codekiln/logseq-gardener/compare/v0.0.76...v0.0.77) - 2026-12-04

### Added

- *(lsp)* list a day's scheduled and deadline tasks from its journal (#794)

## [0.0.76](https://github.com/codekiln/logseq-gardener/compare/v0.0.75...v0.0.76) - 2026-12-04

### Added

- *(lsp)* go to definition on a planning date opens that day's journal (#789)

## [0.0.75](https://github.com/codekiln/logseq-gardener/compare/v0.0.74...v0.0.75) - 2026-12-03

### Added

- *(lsp)* warn when a planning date's weekday names another day (#784)

## [0.0.74](https://github.com/codekiln/logseq-gardener/compare/v0.0.73...v0.0.74) - 2026-12-03

### Added

- *(lsp)* complete the date after SCHEDULED: < and DEADLINE: < (#779)

## [0.0.73](https://github.com/codekiln/logseq-gardener/compare/v0.0.72...v0.0.73) - 2026-12-03

### Added

- *(lsp)* show how long a task ran as an inlay hint (#774)

## [0.0.72](https://github.com/codekiln/logseq-gardener/compare/v0.0.71...v0.0.72) - 2026-12-03

### Added

- *(lsp)* write CLOCK lines when a task starts or ends (#769)

## [0.0.71](https://github.com/codekiln/logseq-gardener/compare/v0.0.70...v0.0.71) - 2026-12-03

### Added

- *(lsp)* list what a #+BEGIN_QUERY block matches (#764)

### Performance

- *(sdk)* update only the edited page in the reference index (#760)

## [0.0.70](https://github.com/codekiln/logseq-gardener/compare/v0.0.69...v0.0.70) - 2026-12-03

### Added

- *(lsp)* list the blocks a query matches (#755)

## [0.0.69](https://github.com/codekiln/logseq-gardener/compare/v0.0.68...v0.0.69) - 2026-12-03

### Added

- *(lsp)* set a block's priority (#750)

## [0.0.68](https://github.com/codekiln/logseq-gardener/compare/v0.0.67...v0.0.68) - 2026-12-03

### Added

- *(lsp)* move every block of a range to its next task state (#745)

## [0.0.67](https://github.com/codekiln/logseq-gardener/compare/v0.0.66...v0.0.67) - 2026-12-03

### Added

- *(lsp)* move a block to its next task state (#740)

## [0.0.66](https://github.com/codekiln/logseq-gardener/compare/v0.0.65...v0.0.66) - 2026-12-03

### Added

- *(lsp)* add a block's nested blocks to a page that has a file (#735)

## [0.0.65](https://github.com/codekiln/logseq-gardener/compare/v0.0.64...v0.0.65) - 2026-12-03

### Added

- *(lsp)* show the page that received the blocks after a merge (#729)

## [0.0.64](https://github.com/codekiln/logseq-gardener/compare/v0.0.63...v0.0.64) - 2026-12-03

### Added

- *(lsp)* merge two pages when a rename targets the title of another page (#724)

## [0.0.63](https://github.com/codekiln/logseq-gardener/compare/v0.0.62...v0.0.63) - 2026-12-03

### Added

- *(lsp)* complete the names of asset files in a link (#719)

## [0.0.62](https://github.com/codekiln/logseq-gardener/compare/v0.0.61...v0.0.62) - 2026-12-03

### Added

- *(lsp)* warn about a link to an asset file that does not exist (#714)

## [0.0.61](https://github.com/codekiln/logseq-gardener/compare/v0.0.60...v0.0.61) - 2026-12-03

### Added

- *(lsp)* fetch inlay hints again when a referenced block changes in another file (#707)

## [0.0.60](https://github.com/codekiln/logseq-gardener/compare/v0.0.59...v0.0.60) - 2026-12-03

### Added

- *(lsp)* turn a block into a page (#702)

## [0.0.59](https://github.com/codekiln/logseq-gardener/compare/v0.0.58...v0.0.59) - 2026-12-02

### Added

- *(lsp)* create the file of a page from a link to it (#697)

## [0.0.58](https://github.com/codekiln/logseq-gardener/compare/v0.0.57...v0.0.58) - 2026-12-02

### Added

- *(lsp)* copy a reference to the block at the cursor (#692)
- *(lsp)* show a referenced block's text after each block reference (#687)

## [0.0.57](https://github.com/codekiln/logseq-gardener/compare/v0.0.56...v0.0.57) - 2026-12-02

### Added

- *(lsp)* complete today, tomorrow and yesterday to a journal and open a day's journal (#682)

## [0.0.56](https://github.com/codekiln/logseq-gardener/compare/v0.0.55...v0.0.56) - 2026-12-02

### Added

- *(lsp)* write a block id when completion references a block without one (#677)

## [0.0.55](https://github.com/codekiln/logseq-gardener/compare/v0.0.54...v0.0.55) - 2026-12-02

### Added

- *(lsp)* answer folding ranges, document symbols and workspace symbols

## [0.0.54](https://github.com/codekiln/logseq-gardener/compare/v0.0.53...v0.0.54) - 2026-11-15

### Added

- rename a property key across the garden from lsg lsp (#660)
- rename a page or tag across the garden from lsg lsp (#655)
- complete page links, tags, block references and properties in lsg lsp (#653)
- report broken block references and duplicate block ids from lsg lsp (#648)
- follow links, list references and hover in lsg lsp (#650)
- start lsg lsp, a language server with an in-memory garden index and a Neovim setup page (#645)

### Fixed

- prepare a release when a package is new since the latest tag (#665)

### Performance

- measure the ableton-set plugin's phone heap on a Set page (#664)

## [0.0.53](https://github.com/codekiln/logseq-gardener/compare/v0.0.52...v0.0.53) - 2026-11-13

### Added

- link a track's routing to the track it names in the ableton-set view (#635)

## [0.0.52](https://github.com/codekiln/logseq-gardener/compare/v0.0.51...v0.0.52) - 2026-11-13

### Added

- show an Ableton Live Set page as a track view (ableton-set plugin) (#629)

## [0.0.51](https://github.com/codekiln/logseq-gardener/compare/v0.0.50...v0.0.51) - 2026-11-13

### Added

- read visited pages offline (#621)

## [0.0.50](https://github.com/codekiln/logseq-gardener/compare/v0.0.49...v0.0.50) - 2026-11-12

### Fixed

- size the install build budget above measurement noise (#616)

## [0.0.49](https://github.com/codekiln/logseq-gardener/compare/v0.0.48...v0.0.49) - 2026-11-12

### Added

- make published gardens installable as apps (#611)

## [0.0.48](https://github.com/codekiln/logseq-gardener/compare/v0.0.47...v0.0.48) - 2026-11-09

### Added

- show the full-recording link and playback status in the episode player (#594)

### Performance

- bring the page-load values back within their budgets (#597)

## [0.0.47](https://github.com/codekiln/logseq-gardener/compare/v0.0.46...v0.0.47) - 2026-11-09

### Added

- write rel=canonical on pages published with --readable-urls (#592)

## [0.0.46](https://github.com/codekiln/logseq-gardener/compare/v0.0.45...v0.0.46) - 2026-11-09

### Fixed

- redraw the Page graph card after a plugin navigation (#583)

## [0.0.45](https://github.com/codekiln/logseq-gardener/compare/v0.0.44...v0.0.45) - 2026-11-09

### Fixed

- reconcile older publishing specs with newer ones and the code (#577)

## [0.0.44](https://github.com/codekiln/logseq-gardener/compare/v0.0.43...v0.0.44) - 2026-11-09

### Fixed

- keep page dates when a page file or graph folder is renamed (#571)

## [0.0.43](https://github.com/codekiln/logseq-gardener/compare/v0.0.42...v0.0.43) - 2026-11-09

### Added

- select every page with --include-all (#564)

### Performance

- keep other search shards when a page is added, removed or renamed (#559)
- record the first-party plugins' phone memory and page loads (#557)

## [0.0.42](https://github.com/codekiln/logseq-gardener/compare/v0.0.41...v0.0.42) - 2026-11-08

### Added

- publish pages that exist only as link targets (#553)

## [0.0.41](https://github.com/codekiln/logseq-gardener/compare/v0.0.40...v0.0.41) - 2026-11-08

### Added

- seek the recording from timestamp-led bullets under Chapters (#549)

## [0.0.40](https://github.com/codekiln/logseq-gardener/compare/v0.0.39...v0.0.40) - 2026-11-08

### Added

- link the previous and next pages in the header (sequence-header plugin) (#548)

## [0.0.39](https://github.com/codekiln/logseq-gardener/compare/v0.0.38...v0.0.39) - 2026-11-08

### Added

- seek the recording from timestamped chapter headings (#544)

## [0.0.38](https://github.com/codekiln/logseq-gardener/compare/v0.0.37...v0.0.38) - 2026-11-08

### Added

- add the podcast-episode plugin with a persistent player (#540)

### Performance

- rewrite only the changed pages and search files after an edit (#537)
- finish the run-advanced-queries measurements (#533)

## [0.0.37](https://github.com/codekiln/logseq-gardener/compare/v0.0.36...v0.0.37) - 2026-11-08

### Added

- run advanced queries at build time (#485 step 3) (#529)

## [0.0.36](https://github.com/codekiln/logseq-gardener/compare/v0.0.35...v0.0.36) - 2026-11-08

### Fixed

- spell a page as Logseq does when a block writes a property name and a reference in another case (#526)

## [0.0.35](https://github.com/codekiln/logseq-gardener/compare/v0.0.34...v0.0.35) - 2026-11-08

### Fixed

- spell an alias name as Logseq does when files refer to it in another case (#522)

## [0.0.34](https://github.com/codekiln/logseq-gardener/compare/v0.0.33...v0.0.34) - 2026-11-08

### Fixed

- spell a repeated alias name as Logseq does (#516)

## [0.0.33](https://github.com/codekiln/logseq-gardener/compare/v0.0.32...v0.0.33) - 2026-11-08

### Fixed

- read a date name with a wrong weekday as Logseq does (#510)

## [0.0.32](https://github.com/codekiln/logseq-gardener/compare/v0.0.31...v0.0.32) - 2026-11-08

### Fixed

- drop the boundary slashes of a page name, as Logseq does (#504)

## [0.0.31](https://github.com/codekiln/logseq-gardener/compare/v0.0.30...v0.0.31) - 2026-11-07

### Fixed

- create the namespace parents of an alias name, as Logseq does (#498)

## [0.0.30](https://github.com/codekiln/logseq-gardener/compare/v0.0.29...v0.0.30) - 2026-11-07

### Fixed

- read no page from a file that holds only whitespace, as Logseq does (#477)

## [0.0.29](https://github.com/codekiln/logseq-gardener/compare/v0.0.28...v0.0.29) - 2026-11-04

### Added

- report rejected property names as a publish diagnostic (#475)

## [0.0.28](https://github.com/codekiln/logseq-gardener/compare/v0.0.27...v0.0.28) - 2026-11-02

### Added

- redirect old page URLs to readable URLs (#471)

## [0.0.27](https://github.com/codekiln/logseq-gardener/compare/v0.0.26...v0.0.27) - 2026-11-02

### Fixed

- record an alias on the page it names too, as Logseq does (#463)

## [0.0.26](https://github.com/codekiln/logseq-gardener/compare/v0.0.25...v0.0.26) - 2026-11-02

### Fixed

- hide the bullet of a block with no text, as Logseq does (#457)

## [0.0.25](https://github.com/codekiln/logseq-gardener/compare/v0.0.24...v0.0.25) - 2026-11-02

### Fixed

- title a page that refers to itself in another spelling as Logseq does (#454)

## [0.0.24](https://github.com/codekiln/logseq-gardener/compare/v0.0.23...v0.0.24) - 2026-11-02

### Fixed

- keep a shared block id on the block Logseq reads first (#448)

## [0.0.23](https://github.com/codekiln/logseq-gardener/compare/v0.0.22...v0.0.23) - 2026-11-02

### Fixed

- show Logseq's warning on a property name it rejects (#446)

## [0.0.22](https://github.com/codekiln/logseq-gardener/compare/v0.0.21...v0.0.22) - 2026-11-02

### Fixed

- drop the property names Logseq rejects, with their references (#440)

## [0.0.21](https://github.com/codekiln/logseq-gardener/compare/v0.0.20...v0.0.21) - 2026-11-02

### Fixed

- keep the spaces inside a page reference's brackets as Logseq does (#432)

## [0.0.20](https://github.com/codekiln/logseq-gardener/compare/v0.0.19...v0.0.20) - 2026-11-02

### Fixed

- label property links with the name as written, as Logseq does (#429)

## [0.0.19](https://github.com/codekiln/logseq-gardener/compare/v0.0.18...v0.0.19) - 2026-11-02

### Fixed

- list every alias in the page properties box as Logseq does (#424)

## [0.0.18](https://github.com/codekiln/logseq-gardener/compare/v0.0.17...v0.0.18) - 2026-11-02

### Fixed

- name the namespace parent of a reference with a space before its slash as Logseq does (#422)

## [0.0.17](https://github.com/codekiln/logseq-gardener/compare/v0.0.16...v0.0.17) - 2026-11-01

### Fixed

- read nested property references and built-in page names as Logseq does (#415)

## [0.0.16](https://github.com/codekiln/logseq-gardener/compare/v0.0.15...v0.0.16) - 2026-11-01

### Fixed

- show page property rows that link to a page with no file (#413)

## [0.0.15](https://github.com/codekiln/logseq-gardener/compare/v0.0.14...v0.0.15) - 2026-11-01

### Fixed

- report each publish diagnostic once, under the file that holds it (#406)
- keep the remembered Properties choice after plugin host navigation (#405)
- describe when publish skips journals in its help (#404)

### Performance

- share page styles and compress reference fragments (#400)

## [0.0.14](https://github.com/codekiln/logseq-gardener/compare/v0.0.13...v0.0.14) - 2026-11-01

### Added

- compare Logseq's own export of a garden with the lsg site (#396)

## [0.0.13](https://github.com/codekiln/logseq-gardener/compare/v0.0.12...v0.0.13) - 2026-11-01

### Fixed

- keep indentation inside nested #+BEGIN_SRC blocks (#390)
- show alias, public and other page properties as Logseq does (#389)

## [0.0.12](https://github.com/codekiln/logseq-gardener/compare/v0.0.11...v0.0.12) - 2026-11-01

### Fixed

- give case-folded namespace folders one readable spelling (#383)

## [0.0.11](https://github.com/codekiln/logseq-gardener/compare/v0.0.10...v0.0.11) - 2026-11-01

### Fixed

- read task markers and alias values as Logseq does (#379)

## [0.0.10](https://github.com/codekiln/logseq-gardener/compare/v0.0.9...v0.0.10) - 2026-11-01

### Fixed

- publish unsafe titles at their digest file under --readable-urls (#375)

## [0.0.9](https://github.com/codekiln/logseq-gardener/compare/v0.0.8...v0.0.9) - 2026-11-01

### Added

- link CLI help to pages on the docs site (#366)

## [0.0.8](https://github.com/codekiln/logseq-gardener/compare/v0.0.7...v0.0.8) - 2026-11-01

### Added

- publish pages at readable namespace URLs (#341)

## [0.0.7](https://github.com/codekiln/logseq-gardener/compare/v0.0.6...v0.0.7) - 2026-11-01

### Fixed

- keep fragment targets below the sticky header (#336)

## [0.0.6](https://github.com/codekiln/logseq-gardener/compare/v0.0.5...v0.0.6) - 2026-11-01

### Fixed

- open Linked References crumbs and bullets in the sidebar (#319)

## [0.0.5](https://github.com/codekiln/logseq-gardener/compare/v0.0.4...v0.0.5) - 2026-11-01

### Fixed

- mark every page link with page-ref for Shift-click (#313)

### Performance

- render each Linked References context once (#308)

## [0.0.4](https://github.com/codekiln/logseq-gardener/compare/v0.0.3...v0.0.4) - 2026-10-31

### Added

- show graph loading with cancel and retry (#299)

### Fixed

- open the site root's home page from nested routes (#295)

## [0.0.3](https://github.com/codekiln/logseq-gardener/compare/v0.0.2...v0.0.3) - 2026-10-31

### Fixed

- open rewritten page links in the right sidebar on Shift-click (#297)

## [0.0.2](https://github.com/codekiln/logseq-gardener/compare/v0.0.1...v0.0.2) - 2026-10-31

### Added

- measure and protect publication speed (#289)

## [0.0.1](https://github.com/codekiln/logseq-gardener/releases/tag/v0.0.1) - 2026-10-31

### Added

- add build plugins that read a publication view (#281)
- load Markdown from every garden folder, as Logseq does (#262)
- publish a site manifest and an optional plugin host (#260)
- publish Logseq flashcards (#248)
- render Logseq queries at build time (#240)
- measure the right sidebar in the parity harness (#236)
- add Logseq's video embeds and YouTube timestamps (#231)
- add Logseq's View as slides (#227)
- add Logseq's graph view and page graph (#225)
- add Logseq's right sidebar (#221)
- match Logseq search with a sharded index (#216)
- find a page's source file with lsg lookup (#212)
- publish Logseq's All pages table (#202)
- match Logseq's namespace hierarchy section (#201)
- match Logseq's linked references, filters, unlinked references and tagged pages (#187)
- render block references and embeds like Logseq (#184)
- render fenced code and tables like Logseq (#177)
- render inline markup like Logseq (#174)
- seek original recordings from dialogue timestamps (#157)
- publish Logseq's page outline with collapse and block zoom (#158)
- publish Logseq's journals and the journals feed (#149)
- add accessible lazy search dialog (#144)
- add selected-source search contract (#141)
- add Logseq's header, left sidebar and More menu (#138)
- add the Logseq parity comparison harness (#131)
- render compact backlink source cards (#104)
- publish linked collapsible page properties (#101)
- add system-aware appearance controls (#84)
- label namespaces and render authored page navigation (#82)
- add filtered published page backlinks
- preserve authored collapsed outlines (#66)
- render full Logseq hierarchies at page bottom
- render published namespace hierarchies
- render selected transclusions and configure the homepage
- *(site)* support custom local stylesheets
- resolve selected garden page aliases
- navigate selected published outline references
- render selected garden audio and HTTPS artwork
- *(cli)* publish selected namespaces through lsg
- publish selected Logseq namespaces as local HTML
- derive Markdown page titles through the SDK
- load Markdown garden sources through the SDK
- select publishing namespaces in the SDK (#13)
- add the lsg CLI and Rust SDK

### Changed

- 🐛 fix: distinguish hosted recording links from local downloads
- Remove review administration from publishing verification
- Clarify page-title decoding and validation sources

### Fixed

- support the weekday token E in journal title formats (#276)
- honor Logseq's all-pages-public setting when selecting pages (#273)
- remember the reader’s Properties choice (#183)
- keep outline disclosure controls reachable (#181)
- count every published page in parity:compare (#253)
- start a block at every unbulleted heading line (#244)
- break long words in outline blocks on phones (#238)
- publish pages whose titles keep spaces around a slash (#196)
- omit generated intermediate hierarchy rows (#133)
- clarify backlink page and context counts (#98)
- space hierarchy path separators
- render email autolinks as mailto links (#70)
- preserve email addresses in published fallbacks

### Performance

- validate static search loading and latency (#156)
