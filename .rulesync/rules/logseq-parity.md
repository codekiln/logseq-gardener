---
root: false
targets: ["*"]
description: "How to write and check a requirement that names Logseq pages"
---

# Logseq parity

Use this rule when you write or review an OpenSpec requirement, a test or a fix that decides which pages `lsg` knows, offers, shows or publishes. When the same change decides how a LazyVim user reaches the feature, such as a key, a picker or a split, follow [Turn a Logseq feature into idiomatic LazyVim](logseq-to-lazyvim.md).

## Match what Logseq's app shows

Parity means what the Logseq 0.10.15 app shows a person, not what its database or export holds. When the export and the app disagree, follow the app, and record the export's extra pages as an expected difference in `mise run parity:pages`. For completion, the app's `[[` menu settles a question. The published export is read-only, so its search can show a page that the menu leaves out. Check the menu in the Logseq desktop app; issue #1038 tracks a task that checks it headless.

A page exists once anything references it as `[[X]]`, a tag or a page-valued property, even with no file. Block references `((uuid))` make no page. [Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md) holds the full rule; link to it instead of restating it.

## Write the requirement

A requirement that names pages states what Logseq 0.10.15 does and links the source: Logseq's code at the `0.10.15` tag, or a check in the app with the steps and what it showed. Then give it a scenario, or a sentence saying why the case does not apply, for each of these pages:

- a page with a file;
- a page that only links name;
- a page that only tags name;
- a page that only a property value names;
- an alias;
- a namespace parent with no file;
- a journal with a file and a journal without one;
- a name written in a different letter case from the page title;
- a page hidden by `public:: false` or by `:hidden` in `logseq/config.edn`;
- the pages Logseq makes for property keys and the pages it creates in every graph, such as `TODO` and `Contents`.

## Close a missing-case bug

When a bug's cause is a missing case, search every capability for the same case before you close the bug: completion, hover, definition, references, the `{{namespace}}` hover, the publisher and the parity tasks. Fix each one in the same change, or open an issue labelled `parity` for each one you leave.
