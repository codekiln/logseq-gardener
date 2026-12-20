## Context

[Issue #1178 · Support opt-in Seedling, Budding, and Evergreen page maturity](https://github.com/codekiln/logseq-gardener/issues/1178) asks for an opt-in, file-backed page maturity label that uses the three growth stages Maggie Appleton describes in [A Brief History & Ethos of the Digital Garden](https://maggieappleton.com/garden-history): Seedling, Budding and Evergreen. A stage describes how much tending a page has had. It does not describe the page's age, freshness, truth or authority.

`lsg` has no maturity convention today: no code, spec or docs page reads a `maturity`, `stage` or `growth` property. `lsg` already has first-party plugins (`ableton-set`, `podcast-episode`, `sequence-header`) that a garden turns on with `:lsg/plugins` in `logseq/config.edn`, that choose pages by their authored page properties, and that load their module only on pages that have an entry. `sequence-header` already draws links in the page header.

## Goals / Non-Goals

**Goals:**

- A garden author sets `maturity:: seedling`, `budding` or `evergreen` on a page in Logseq or LazyVim, turns on the plugin once, and readers see the stage on the published page.
- A garden that leaves the plugin off publishes the same site as before. On a garden that turns it on, a page with no `maturity::` property looks the same to a reader as before.

**Non-Goals:**

- Show when a page was planted and last tended, and an optional era, beside the stage.
- Add `maturity::` by hand to the older `CursorAI/…` pages, the notes about the Cursor editor in [codekiln/logseq-encode-garden](https://github.com/codekiln/logseq-encode-garden), to try the labels on a real garden.
- Let a reader filter the All Pages list or search results by stage.

## Decisions

### Ship the label as a first-party plugin

A first-party plugin stays off until a garden names it in `:lsg/plugins`, which is the opt-in that [Issue #1178 · Support opt-in Seedling, Budding, and Evergreen page maturity](https://github.com/codekiln/logseq-gardener/issues/1178) asks for. The plugin also gets what every first-party plugin already has: it picks pages by their properties, the browser loads its code only on those pages, and `mise run parity:budgets` holds it to a size limit. Drawing the label on every garden's pages would need a new setting to keep it off, and would put a wrong label on a garden that already uses `maturity::` for something else.

### Read a single `maturity::` page property

No existing convention competes, so the property is `maturity::`, as the issue suggests. The plugin reads the page's first property block only, like other page properties. Values match case-insensitively after trimming, and a value written as a page link, such as `maturity:: [[budding]]`, counts the same as the plain word, because Logseq turns property text into page references by default. Any other value, including several values, gives no label.

### Show nothing for a missing, unknown or hidden value

The plugin shows no label for a value it does not recognise, and the build still succeeds, because a wrong label misleads a reader more than a missing one. When a garden hides `maturity` with `:block-hidden-properties`, the author has asked that readers not see the stage, so the plugin draws no label on any page. The plugin leaves the `maturity` property row as it is: a page shows the row unless the garden hides it.

### Describe each stage in the label

The label shows the stage name and carries a one-line description as accessible text, so a reader who has never seen the vocabulary learns what it means:

- Seedling: an early, rough note.
- Budding: a note that has been revised and clarified.
- Evergreen: a reasonably complete note that may still change.

## Risks / Trade-offs

- [The page `budding` appears in Logseq's graph because the property value is a page reference] → Logseq does this for any property value, with or without the plugin. `lsg publish` treats `budding` like any page that exists only because something links to it, and the [published-reference-only-pages spec](https://github.com/codekiln/logseq-gardener/blob/main/openspec/specs/published-reference-only-pages/spec.md) says when such a page is published.
- [Authors misspell a stage and see no label] → The First-Party Plugins page lists the exact values. A warning at build time can come later if authors ask for it.

## Migration Plan

None. The plugin is off until a garden lists it, and turning it off again removes every file it wrote.

## Open Questions

None.
