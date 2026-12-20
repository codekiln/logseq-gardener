## Context

Logseq 0.10.15 renders a block's first line as one title element, a `span.inline` or a heading, and adds the marker in lower case to its classes ([`build-block-title` in block.cljs L1965-1967](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1965-L1967)). The checkbox, the marker label, the priority and the text are inside that element. `lsg publish` wrapped only the text of a `DONE` or `CANCELED` block, in `span.task-done`, and gave other tasks no class.

## Goals / Non-Goals

**Goals:**

- A rule in a garden's `custom.css` that targets a Logseq task class styles the published task the same way.

**Non-Goals:**

None.

## Decisions

### Wrap each task's first line in a span named for its marker

The publisher opens `<span class="<marker>">` before the checkbox and closes it after the tags, inside any heading element. The class is the marker word as the block writes it, in lower case, so `CANCELLED` gives `cancelled` and `CANCELED` gives `canceled`, as in Logseq. A block reference to a task carries the same span, because Logseq renders the reference's title with the same function.

Alternatives considered:

- Add `done` beside `task-done` on the old span. A rule for `.todo` or `.later` would still miss, and the line would cover the text only, where Logseq's covers the priority too.
- Put the class on the `li`. Logseq's class sits on the title, so a rule such as `.done a` would then reach the children's links too.

## Risks / Trade-offs

- [A garden's stylesheet that targeted `.task-done` stops matching] → Only lsg's site used `task-done`, so no Logseq stylesheet targets it. A person who wrote a rule for it changes the selector to `.done, .canceled, .cancelled`, which [lsg/How-To/Customize-a-Published-Site](https://codekiln.github.io/logseq-gardener/lsg/How%20To/Customize%20a%20Published%20Site/) and the changelog name.
