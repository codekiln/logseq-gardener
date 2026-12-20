## 1. Share the publisher's preparation

- [x] 1.1 Split `publish_site_with_options` into a shared `build_site` that prepares the garden and either publishes or hands a `PreviewSite` to a callback
- [x] 1.2 Move the body of one selected page into a closure that publishing and the preview both call
- [x] 1.3 Add `SiteOptions::every_page`, so the preview treats every page as public while `lsg publish` keeps withholding
- [x] 1.4 Check that `lsg publish` writes the same files as before on the docs graph

## 2. Serve the preview

- [x] 2.1 Add `lsg preview [--graph PATH] [--port N]` with a standard-library HTTP server on `127.0.0.1`, `/_lsg/open` and `/_lsg/revision`
- [x] 2.2 Cache answers per revision, watch the garden with `notify`, and prepare it again after 150 ms without a change
- [x] 2.3 Leave out a title that cannot share the site, and prepare again
- [x] 2.4 Add `lsg preview help`
- [x] 2.5 Test that a page matches the published page, that the files it loads are served, that a withheld page shows, and that a change on disk shows

## 3. Open the preview from Neovim

- [x] 3.1 Add `lua/lsg/preview.lua`, `:Lsg preview` and the key `<localleader>v`, and stop the servers when Neovim exits
- [x] 3.2 Check in `mise run lsp:nvim-check` that `:Lsg preview` opens an address that leads to the page

## 4. Document and measure

- [x] 4.1 Add `lsg/How To/Preview a page in a browser` and the key to the Neovim pages
- [x] 4.2 Measure the first and later pages on the encode garden and record the numbers in the design and the pull request
- [x] 4.3 Add a journal entry
