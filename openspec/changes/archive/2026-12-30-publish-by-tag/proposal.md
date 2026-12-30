## Why

`lsg publish` chooses pages only by namespace. A set of pages that share a tag but live in different namespaces needs one `--include` per namespace, and each new namespace needs another. The docs site shows the cost: its example pages all carry `tags:: [[lsg/Example]]`, yet the publish task lists `--include Foods`, and every later example namespace would need its own entry ([Issue #1211](https://github.com/codekiln/logseq-gardener/issues/1211)). codekiln also plans to give the garden Logseq entities, pages grouped by kind such as Person, where tag or property matters more than namespace. Selecting by tag lets one option name the group. The close alternative, selecting by any property value, is broader than the need today; the design's Context compares the two.

## What Changes

- Add a repeatable `--include-tag TAG` option to `lsg publish`. It selects each page whose leading `tags::` names the tag, in any letter case or through one of the tag page's aliases. It works beside `--include`, `--include-all` and `--exclude`, and `--exclude` still wins.
- Add the same selection to the SDK's `NamespaceSelection`, so other callers get it.
- Switch the `docs:site` task to select the example pages with `--include-tag lsg/Example` in place of `--include Foods`.
- Describe the option in `lsg publish help`, the publish options reference and the How To for publishing selected pages.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `cli-static-publishing`: `lsg publish` accepts `--include-tag` and selects the pages each tag names.

## Impact

- `crates/logseq-gardener-sdk/src/publishing.rs` and `publication.rs`: tag selection.
- `src/cli.rs` and `src/help.rs`: the option and its help.
- `.mise/tasks/docs/site`: the docs site's selection.
- `logseq-gardener-docs/pages/lsg___How-To___Publish-Selected-Namespaces.md` and `lsg___Ref___Publish-Options.md`.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
