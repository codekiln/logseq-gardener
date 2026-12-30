## 1. SDK

- [x] 1.1 Add included tags to `NamespaceSelection`, with validation and an `IncludeTag` selector list in errors
- [x] 1.2 Select tagged pages in `select_pages`, resolving each tag's aliases and letter case, with exclusion winning
- [x] 1.3 Add unit tests in `publishing.rs` and an SDK test covering the spec's scenarios

## 2. CLI

- [x] 2.1 Add `--include-tag` to `lsg publish` and pass it to the SDK
- [x] 2.2 Describe `--include-tag` in `lsg publish help`
- [x] 2.3 Add CLI tests for the option and for an invalid tag

## 3. Docs site and guides

- [x] 3.1 Switch `docs:site` from `--include Foods` to `--include-tag lsg/Example`
- [x] 3.2 Update the publish options reference and the How To for publishing selected pages
- [x] 3.3 Add a journal entry for today

## 4. Check

- [x] 4.1 Run `cargo test`, `mise run docs:site` and `openspec validate --strict publish-by-tag`
