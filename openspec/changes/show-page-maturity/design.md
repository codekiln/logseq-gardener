## Context

[Issue #1178](https://github.com/codekiln/logseq-gardener/issues/1178) asks for an opt-in, file-backed page maturity label that uses the three growth stages Maggie Appleton describes in [A Brief History & Ethos of the Digital Garden](https://maggieappleton.com/garden-history): Seedling, Budding and Evergreen. A stage describes how much tending a page has had. It does not describe the page's age, freshness, truth or authority.

`lsg` has no maturity convention today: no code, spec or docs page reads a `maturity`, `stage` or `growth` property. `lsg` already has first-party plugins (`ableton-set`, `podcast-episode`, `sequence-header`) that a garden turns on with `:lsg/plugins` in `logseq/config.edn`, that choose pages by their authored page properties, and that load their module only on pages that have an entry. `sequence-header` already draws links in the page header.

## Goals / Non-Goals

**Goals:**

- A garden author sets `maturity:: seedling`, `budding` or `evergreen` on a page in Logseq or LazyVim, turns on the plugin once, and readers see the stage on the published page.
- Gardens without the plugin, and pages without the property, publish exactly as before.

**Non-Goals:**

- Show when a page was planted and last tended, and an optional era, beside the stage.
- Hand-label the Encode Garden's older Cursor notes as a pilot.
- Let a reader filter the All Pages list or search results by stage.

## Decisions

### Ship the label as a first-party plugin

The plugin system already gives opt-in through `:lsg/plugins`, page selection by authored property, on-demand loading and budget rows. A built-in feature would need a new setting to stay opt-in. Alternative considered: render the label in the server-side page header for every garden. Rejected because the issue asks for opt-in and because a garden that uses `maturity::` for another meaning would get a wrong label.

### Read a single `maturity::` page property

No existing convention competes, so the property is `maturity::`, as the issue suggests. The plugin reads the page's first property block only, like other page properties. Values match case-insensitively after trimming, and a value written as a page link, such as `maturity:: [[budding]]`, counts the same as the plain word, because Logseq turns property text into page references by default. Any other value, including several values, gives no label.

### Show nothing for a missing, unknown or hidden value

A wrong badge misleads readers more than a missing one, so an unrecognised value gives no entry and no error. A garden that hides `maturity` with `:block-hidden-properties` has asked that readers not see the value, so the plugin gives no entry for it either. The property row itself keeps its existing behaviour: shown when visible, hidden when hidden.

### Describe each stage in the label

The label shows the stage name and carries a one-line description as accessible text, so a reader who has never seen the vocabulary learns what it means:

- Seedling: an early, rough note.
- Budding: a note that has been revised and clarified.
- Evergreen: a reasonably complete note that may still change.

## Risks / Trade-offs

- [The page `budding` appears in Logseq's graph because the property value is a page reference] → This is Logseq's normal behaviour for any property value and is unchanged by the plugin. The reference-only page rules already decide whether that page is published.
- [Authors misspell a stage and see no label] → The First-Party Plugins page lists the exact values. A warning at build time can come later if authors ask for it.

## Migration Plan

None. The plugin is off until a garden lists it, and turning it off again removes every file it wrote.

## Open Questions

None.
