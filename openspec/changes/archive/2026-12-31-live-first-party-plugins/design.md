## Decision

`render_text` runs each first-party build step on the edited page alone and draws the page with the metadata and anchors that step gives it. The step reads the other prepared pages only through a lookup by route, which `ableton-set` uses for the pages a Set embeds. Each live update carries the page's plugin metadata when it changed, and the host swaps in the new metadata before it calls plugins. `PrepareAgain::Plugins` remains for gardens with a build plugin that is not first-party.

## Context

[PR #2135 · site plugins follow live page changes](https://github.com/codekiln/logseq-gardener/pull/2135) made the live web view load the plugins `:lsg/plugins` turns on and tell them about changes. `render_edited` in `crates/logseq-gardener-sdk/src/site/mod.rs` still refuses a page that any build plugin contributed rows, anchors or metadata to, and a page a first-party step would place anchors on. Every page a first-party plugin serves has metadata, so none of them redraws before a save.

The first-party build steps in `crates/logseq-gardener-sdk/src/first_party.rs` each go through `FirstPartyInputs::pages` and choose pages by their properties and outline:

- `page-maturity` reads the page's `maturity::` property.
- `podcast-episode` reads the recording link, the chapter headings and their offsets, which become `source-block` anchors.
- `sequence-header` reads `prev::` and `next::` and resolves them through the name index.
- `ableton-set` reads the Set page and the pages it embeds, from a map it builds out of every page.

`render_edited` already runs every first-party step on the edited page alone, to find out whether the step would place anchors there. The spec "Render as fast as a prepared page" requires `render_text` to take time that grows with the edited page, not the garden.

In the browser, the host reads page metadata once, from the `script[data-lsg-page]` element in the page's head, and passes it to each `onPageAdopted` call. A live update replaces parts of `<main>` and never touches the head.

## Goals / Non-Goals

**Goals:**

- A page a first-party plugin serves redraws in the live view as the person types, with the metadata and anchors a save would give it.
- Plugins on that page get their `onPageAdopted` call again, or an `onPageChanged` event, after each change. A plugin that listens only for adoption gets the current metadata, and a plugin whose page metadata appears while the person types loads then.

**Non-Goals:**

- Redrawing other pages whose metadata depends on the edited page, such as a Set page that embeds the track page being edited, or the neighbour of a `sequence-header` page. The live view draws only the page being edited, and those pages update after a save, as other cross-page changes do.
- Live redraws with a garden's own `--plugin` plugins, which [Issue #2140 · Load a garden's own site plugins in the live view](https://github.com/codekiln/logseq-gardener/issues/2140) covers.

## Decisions

### Run the step on the page alone, with a lookup for the rest

Each first-party step gets `pages` holding only the edited page, and a new `FirstPartyInputs::document` lookup that answers a route with that route's document, the edited one for the edited route. `ableton-set` reads embedded pages through the lookup instead of building a map of every page.

Alternative: run each step on every page with the edited one swapped in. That gives the same metadata for the edited page with no change to the steps, but each keystroke would read every page's properties, against the timing requirement.

### Take the step's metadata straight from the step

`FirstPartyStep` gains `metadata`, the entries its step chose, by page id. `render_edited` takes the edited page's entry for each plugin and checks it against the metadata limit with the page's visible plugin properties, as `contributions::resolve` does at preparation. An entry over the limit answers `PrepareAgain::Plugins`, so the save reports the problem as it does today.

Alternative: build a `PublicationView` for the page and run `contributions::resolve`. That repeats every check but builds a view of the garden for each keystroke.

### Send changed metadata in the update

The live view remembers the `data-lsg-page` JSON it last sent for each page and adds it to an update as `page` when it changed. `live.js` hands it to the live host module, which asks the published host to replace its page record and the head's script before calling plugins. A plugin that listens only for adoption gets the new metadata in its next call, and the host loads a plugin whose entry the new metadata adds. A plugin that also listens for changes is not adopted again, so it keeps the metadata it had until the reader leaves the page; a later change can add `metadata` to the change event if a plugin needs it.

Alternative: send the metadata in every update. Most keystrokes leave it alone, so sending it only on change keeps updates small.

## Risks / Trade-offs

- [A first-party step added later reads other pages in a way the lookup doesn't cover] → The lookup is the only way the inputs give a step another page's outline, and `tests/one_page_render.rs` draws a page of each first-party plugin from new text and compares it, metadata and anchors included, with a fresh preparation of that text. Metadata that comes from page properties can't change in a live redraw, because a change to page properties answers `PageProperties`.
- [Diagnostics a step finds on the edited text, such as a recording that isn't published] → The live render drops them; the save reports them, as it reports every other diagnostic.

## Migration Plan

None. Published sites and `lsg preview` draw pages as before; only the live view's answers change.

## Open Questions

None.
