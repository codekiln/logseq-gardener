## 1. Server

- [x] 1.1 Let the SDK's embed layout run each embedded page's queries once and add their result lines under each query's last line
- [x] 1.2 Run the queries in `lsg/embeds`, and send each result line's query kind
- [x] 1.3 Test a page embed and a block embed of a `:parent-block` query in `tests/lsp_embeds.rs`

## 2. Plugin

- [x] 2.1 Draw result lines in the query colours, and hide them when the query switch is off
- [x] 2.2 Fetch embeds that show results again after another page changes, waiting while you type

## 3. Docs

- [x] 3.1 Update the Block References and Embeds audit page and the docs journal
- [x] 3.2 Try it with `mise run nvim:try` on a copy of a real garden
