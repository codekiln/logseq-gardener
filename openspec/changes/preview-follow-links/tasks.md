## 1. Share the publisher's later steps

- [ ] 1.1 Move the bodies of the namespace-page and reference-only-page loops in `build_site` into closures that publishing and the preview both call
- [ ] 1.2 Move the All pages screens and the start of the graph into closures, and add `Feed::batch`, which names the journals of one feed page
- [ ] 1.3 Check that `lsg publish` writes the same files as before on the docs graph

## 2. Serve the pages

- [ ] 2.1 Route namespace pages, reference-only pages and journals without a file in the preview's renderer
- [ ] 2.2 Serve All pages with its list data, the journals feed one batch at a time, and the page at `/`
- [ ] 2.3 Serve the graph view, its layout files and each page's graph data, starting the graph on first request
- [ ] 2.4 Apply publishing's additions to a page's head for every kind of page, and replace the 404 notice
- [ ] 2.5 Test that each kind of page matches the published file and that every link on a served page answers `200`

## 3. Try, document and measure

- [ ] 3.1 Follow links in the encode garden's preview to a namespace page with no file, a page that only a link names, a journal and All pages, and measure a first click
- [ ] 3.2 Update `lsg/How-To/Preview-a-Page-in-a-Browser`, the `\v` keymap page, the CLI help, the Links and pages audit page and the audit index
- [ ] 3.3 Add a journal entry
