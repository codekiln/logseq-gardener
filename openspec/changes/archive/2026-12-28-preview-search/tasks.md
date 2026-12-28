## 1. Serve search in the preview

- [x] 1.1 Move the search loader that publishing adds to each page into code that publishing and the preview share
- [x] 1.2 Pass each page's search anchors to the preview's renderer, and add the search loader to each page's head
- [x] 1.3 Build the search files on their own thread on the first request for one, indexing every block that asks for an anchor
- [x] 1.4 Turn on search in `lsg preview`
- [x] 1.5 Test that the preview's pages and search files match `lsg publish --search`, and that a withheld page is found

## 2. Try, document and measure

- [x] 2.1 Search the encode garden's preview from a page opened with `\v`, pick a block result, and measure the first search and the preparation
- [x] 2.2 Update `lsg/How-To/Preview-a-Page-in-a-Browser`, `lsg/Ref/Search-Dialog` and the Links and pages audit page
- [x] 2.3 Add a journal entry
