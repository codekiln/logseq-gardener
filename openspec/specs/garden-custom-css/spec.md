## Purpose

Define how `lsg`'s local browser views, the live view and `lsg preview`, style pages with the garden's `logseq/custom.css`, as Logseq 0.10.15 does, and restyle them when the file changes.

## Requirements

### Requirement: Local views load the garden's custom.css

The live view and `lsg preview` SHALL link the garden's `logseq/custom.css` in every page they serve, after `lsg`'s own stylesheet, as Logseq 0.10.15 loads it after its own styles ([`ui.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/ui.cljs#L110-L116)). The link SHALL be `custom.css?v=` followed by a digest of the file's contents, and the site SHALL serve the file's contents unchanged at `custom.css`. A missing or empty file SHALL add no link. A `--stylesheet` given to the build SHALL take the file's place. `lsg publish` SHALL load the garden's file only when the file is given with `--stylesheet`.

This requirement does not decide which pages `lsg` knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

#### Scenario: A garden with custom.css

- **WHEN** a garden's `logseq/custom.css` holds `.done { text-decoration: none }` and a person opens a page in the live view or the preview
- **THEN** the page's head links `custom.css?v=<digest>` after `lsg-site.css`, and the route `custom.css` answers with the file's contents

#### Scenario: A garden without custom.css

- **WHEN** a garden has no `logseq/custom.css`, or the file is empty
- **THEN** the pages link no `custom.css`

#### Scenario: Publishing ignores the garden's file

- **WHEN** a person runs `lsg publish` without `--stylesheet` on a garden with `logseq/custom.css`
- **THEN** the published pages link no `custom.css`

### Requirement: The garden's custom.css follows the stylesheet rules

The garden's `custom.css` SHALL be a regular file, and neither the garden's `logseq/` folder nor the file SHALL be a symbolic link. A file that breaks a rule SHALL stop the preparation with an error that names the file.

#### Scenario: A linked custom.css

- **WHEN** `logseq/custom.css` is a symbolic link
- **THEN** preparing the garden fails with an error that names `logseq/custom.css`

### Requirement: A saved custom.css restyles the open page

When `logseq/custom.css` changes on disk, the preview SHALL reload each open page, and the live view SHALL send each browser the new stylesheet address, which the browser SHALL put in place of the old link without reloading the page. When the file is removed or emptied, the live view SHALL send `null` and the browser SHALL remove the link.

#### Scenario: Saving custom.css in the live view

- **WHEN** a browser shows a page in the live view and the person saves a change to `logseq/custom.css`
- **THEN** the browser's update carries `styles` with the new `custom.css?v=<digest>` address, and the page's link points at it while the page keeps its place

#### Scenario: Saving custom.css in the preview

- **WHEN** a browser shows a page in the preview and the person saves a change to `logseq/custom.css`
- **THEN** the page's bytes change, so its reload script reloads the page with the new link
