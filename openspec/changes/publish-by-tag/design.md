## Context

`lsg publish` selects pages with `--include` and `--exclude` namespace roots, or with `--include-all`. A namespace root selects the page with that exact title and every page under it. Selection compares titles exactly, in the case they are written.

The docs site's example pages carry `tags:: [[lsg/Example]]`, added in [PR #1202](https://github.com/codekiln/logseq-gardener/pull/1202). Today they all sit under `Foods`, so `docs:site` publishes them with `--include Foods`. An example in another namespace would need its own `--include`, and a reader of the task can't tell that `Foods` is there because of the tag.

This change considered selecting by tag and selecting by any property value:

- **Select by tag.** One option names the tag page. It matches how the docs graph already marks its examples and how Logseq lists a tag's pages under "Pages tagged with".
- **Select by any property value**, such as `--include-property type=Example`. It covers tags and more, and may suit codekiln's planned Logseq entities: pages grouped by kind, such as Person or Meeting. It needs a syntax for keys and values and rules for each kind of value, and no caller needs it yet.

This change takes the tag option. A property option can come later with the same selection shape.

Logseq 0.10.15 lists the pages tagged with a page in its "Pages tagged with" section. Its query, [`get-tag-pages`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L78-L89), finds pages whose `:block/tags` hold the page with the lower-cased name, so letter case never matters there. It doesn't follow aliases: a page tagged with an alias appears in no page's list, though clicking that tag opens the alias's page. lsg's published "Pages tagged with" section already resolves a tag that names an alias to the alias's page, so the page tagged with the alias is listed under that page (`tagged_with` in `crates/logseq-gardener-sdk/src/references.rs`).

## Goals / Non-Goals

**Goals:**

- Select pages for `lsg publish` by the tags they carry, beside the namespace options.
- Publish the docs site's example pages by their tag.

**Non-Goals:**

- Select pages by any property value, for codekiln's planned Logseq entities.

## Decisions

### `--include-tag` adds pages; `--exclude` still wins

A page is selected when an `--include` root matches it, `--include-all` is given, or its tags name an `--include-tag` tag; and no `--exclude` root matches it. Tags add to the namespace selection, so `--include lsg --include-tag lsg/Example` publishes both groups. Exclusion stays the one way to remove pages, as it is today. A separate `--exclude-tag` waits for a caller who needs it.

An alternative was to make tags narrow the namespace selection, so `--include Foods --include-tag lsg/Example` would publish only tagged pages under `Foods`. That makes the same option add pages alone and remove them beside `--include`, which is harder to learn.

### A tag selects the tagged pages only

`--include-tag lsg/Example` selects the pages whose `tags::` name `lsg/Example`. It doesn't select their namespace descendants, and it doesn't select the tag page itself unless that page is tagged too. A namespace page with no file is still written when a page under it is published, as with `--include`.

### Letter case doesn't matter

A tag matches when its name and the page's tag have the same lookup key: compared without letter case, as Logseq compares page names. `--include-tag LSG/example` selects a page with `tags:: [[lsg/Example]]`.

### A tag's aliases count as the tag

When a page's tag names an alias of the tag page, the page is selected, and `--include-tag` given an alias selects the same pages as the page's title. This follows lsg's published "Pages tagged with" section rather than Logseq's narrower list. Then `--include-tag X` publishes the pages that X's published section lists, the site never shows a tagged page it left out because of how the tag was spelled, and a reader who clicks the alias tag in Logseq lands on the same page. This design records the difference from Logseq's list. The difference doesn't change which pages exist, so `mise run parity:pages` is unaffected.

When the tag names a title of one page and an alias of another, the title wins, as it does for links. So an alias of the tag page that is another page's title doesn't count as the tag. When it names no page with a file, it matches the pages whose tag is spelled that way, so a tag page with no file of its own still selects its pages.

### Tags come from the page's leading `tags::`

A page's tags are the names in the last `tags::` property of its first block, read as Logseq reads them: page references, `#tags` and comma-separated names. A `tags::` property on a later block tags that block, not the page, so it doesn't select the page, as in Logseq.

### Journals stay governed by `--journals`

Journals are outside namespace selection today, and `--journals` publishes all of them. Tags follow the same rule: a tagged journal is published with `--journals` and left out without it.

### Withholding is unchanged

A page selected by its tag is still withheld when it is marked `public:: false`, or when the garden publishes only pages marked `public:: true` and it isn't one.

### The tag is checked like a namespace root

An `--include-tag` value must have no empty segment, no whitespace at either end of a segment and no control character. A bad value fails before output is created, naming the option and its position without echoing the text, as a bad `--include` root does.

## Risks / Trade-offs

- [A misspelled tag selects nothing, with no warning] → Same as a misspelled `--include` root today; the report's page count shows it.
- [lsg's tag selection includes pages Logseq's own "Pages tagged with" list leaves out] → Recorded above as a deliberate match to lsg's published section.
