## 1. Renderer

- [ ] 1.1 Draw `{{renderer …}}` as an empty `span.lsg-renderer` with its trimmed arguments in `data-lsg-renderer`, nothing inside a block reference's link or a breadcrumb, and no diagnostic
- [ ] 1.2 Update the renderer unit test for the slot, its escaped arguments and the missing diagnostic

## 2. Plugin host

- [ ] 2.1 Add `host.onMacroRendererSlotted(listener)` to the site host: call it for the current slots at once and after each adoption, pass `{ element, arguments, block, page, signal }`, and clear it with the plugin's other listeners
- [ ] 2.2 In the live host, fill the slots of changed and added blocks with the block's signal before `onPageChanged` listeners run, fill every slot after a whole replacement, and skip the adoption fill when a version 1 plugin is adopted again after a change
- [ ] 2.3 Give a slot filled on adoption in the live view a signal that also aborts when its block changes or is removed
- [ ] 2.4 Keep clicks and Shift-clicks inside `.lsg-renderer` from opening the block editor or selecting the block

## 3. Tests

- [ ] 3.1 Add a published case to `mise run plugins:browser-test`: a slot filled with its arguments and block name, a slot left empty, and a new call with the old signal aborted after navigation
- [ ] 3.2 Add `mise run live:renderer-browser-test`: refill on a change to the slot's block, no call for another block, an aborted signal on removal, one call per slot with a version 1 plugin active, and a click on a plugin's button that leaves the editor closed; run it in CI

## 4. Docs

- [ ] 4.1 Document `onMacroRendererSlotted` in `lsg/Ref/Plugin-Host-API` and show it in `lsg/How-To/Add-a-Site-Plugin`
- [ ] 4.2 Update `lsg/Ref/Rendering-and-Assets` for the slot, and the Plugins row of the Keyboard Shortcuts audit page
- [ ] 4.3 Write the journal entry file and the pull request's Changelog bullet

## 5. Try it

- [ ] 5.1 Build a release and try a `{{renderer}}` plugin with `mise run nvim:try --garden` on a copy of logseq-encode-garden, in the live view
