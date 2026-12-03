## 1. SDK

- [x] 1.1 Plan a merge in `GardenIndex::rename_page` when the new name is the title of another page: `PageMerge`, `RenamePlan::merges` and `DocumentChange::delete`
- [x] 1.2 Unit test a merge with properties, self links, namespace children and a page whose title holds a link; the line breaks at the end of the page that gets the blocks; a name without a file; a journal; and a title in front matter

## 2. Server

- [x] 2.1 Write a `delete` operation for the renamed page's file in the workspace edit
- [x] 2.2 Answer with an error when the plan deletes a file and the editor does not advertise the `delete` resource operation

## 3. End-to-end tests

- [x] 3.1 Extend `tests/lsp_rename.rs` with a merge applied to the fixture garden with UTF-8 and UTF-16 positions and an open buffer, an editor that deletes no files, and a refusal for an alias of another page

## 4. Neovim and documentation

- [x] 4.1 Describe the merge under "Rename a page or a tag" in `lsg/How To/Edit a Garden in Neovim`
- [x] 4.2 Extend `mise run lsp:nvim-check` to merge `multi word` into `Pear tart`
- [x] 4.3 Describe the merge in `lsg/Ref/Command Line` and in `lsg lsp help`
- [x] 4.4 Record the request's response time on the encode garden in `design.md` and in the PR
