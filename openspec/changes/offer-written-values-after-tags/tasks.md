## 1. Completion

- [ ] 1.1 Replace `CompletionKind::PropertyPage` with a value kind for a list key that keeps the key and completes the name after the last comma
- [ ] 1.2 Offer the values written for a list key, split into names as `get-property-values` splits them, ranked as other values
- [ ] 1.3 Update the SDK tests and add tests for each scenario of "Property candidates"
- [ ] 1.4 Update `tests/lsp_completion.rs` and any LSP test that expected every page name in a `tags::` value

## 2. Finish

- [ ] 2.1 Run `cargo test`, `cargo clippy` and `openspec validate --strict`
- [ ] 2.2 Add a docs journal entry and run `rumdl check` on the changed Markdown
