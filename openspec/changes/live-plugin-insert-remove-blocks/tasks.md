## 1. Compute the edits

- [ ] 1.1 Add `blocks::insert(text, line, content, sibling, before)`, returning the new page text and the new block's line, with unit tests for the four places, a child of a block without children, and blank lines after a subtree
- [ ] 1.2 Add `blocks::remove(text, line)`, returning the page text without the block and its children, with unit tests for a block with children, the last block and the only block

## 2. Send and confirm them

- [ ] 2.1 Accept `action: "insert"` with `sibling` and `before`, and `action: "remove"`, in `/_lsg/live/edit`, and route them to the new functions in `mod.rs`
- [ ] 2.2 Confirm an edit that only removes lines by the line after the removal, or by the line before it ending the page, with a test that a dropped removal settles as `stale`
- [ ] 2.3 Add `host.insert` and `host.remove` to the live host module and pass them through the site host; leave them out of the published host
- [ ] 2.4 Add integration tests in `tests/lsp_live_view.rs` for an insert that lands with its new name, a stale insert, and a removal that lands

## 3. Document and try

- [ ] 3.1 Document both members in `lsg/Ref/Plugin-Host-API`, with how each maps to Logseq's `insertBlock` and `removeBlock`
- [ ] 3.2 Show a plugin that inserts and removes a block in `lsg/How-To/Add-a-Site-Plugin`
- [ ] 3.3 Update the Logseq-Desktop-in-Neovim audit row for plugins, add the journal entry file, and write the Changelog bullet in the pull request
- [ ] 3.4 Try both members with `mise run nvim:try --garden` on a copy of logseq-encode-garden
