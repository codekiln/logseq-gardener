## Why

The namespace hierarchy journey expects the hover's Hierarchy to list the rows Logseq lists, as `:lsg/hierarchy-rows :logseq` does. A garden that sets `:lsg/hierarchy-rows :with-files`, as the encode garden now does, gets a hover that lists only pages with a file, each labelled by its path below the namespace, and the journey reported those rows as failures (#1085).

## What Changes

- The journey reads `:lsg/hierarchy-rows` from the garden's config. With `:with-files` it samples namespaces with at least one page with a file under them, expects the first of those pages labelled by its path below the namespace, and expects no page that only links name.
- The completion step is not governed by the setting and is unchanged.
- The report names the setting.

## Capabilities

### New Capabilities

### Modified Capabilities

- `language-server`: the namespace hierarchy journey follows the Hierarchy rows setting.

## Impact

`scripts/lsp/journeys.py`.
