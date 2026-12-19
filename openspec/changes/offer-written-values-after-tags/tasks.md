## 1. Completion

- [x] 1.1 Replace `CompletionKind::PropertyPage` with a value kind for a list key that keeps the key and completes the name after the last comma
- [x] 1.2 Offer the values written for a list key, split into names as `get-property-values` splits them, ranked as other values
- [x] 1.3 Update the SDK tests and add tests for each scenario of "Property candidates"
- [x] 1.4 Update `tests/lsp_completion.rs` and any LSP test that expected every page name in a `tags::` value
- [x] 1.5 Type `tags:: [[mise file task` in the LazyVim order check, and update the completion tables in the docs

## 2. Finish

- [x] 2.1 Run `cargo test`, `cargo clippy` and `openspec validate --strict`
- [x] 2.2 Add a docs journal entry and run `rumdl check` on the changed Markdown
