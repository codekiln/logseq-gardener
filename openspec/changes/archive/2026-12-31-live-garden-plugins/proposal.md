## Why

A site plugin that a person writes for their garden can't run in the live web view. The view loads only the plugins that ship with `lsg` and that `:lsg/plugins` turns on, so a plugin that changes a block with `host.edit`, such as the Clear button in [lsg/How-To/Add-a-Site-Plugin](https://codekiln.github.io/logseq-gardener/lsg/How-To/Add-a-Site-Plugin/), has nowhere to run. [Issue #2140 · Load a garden's own site plugins in the live view](https://github.com/codekiln/logseq-gardener/issues/2140) asks for a way to name them.

## What Changes

- A garden lists its own site plugins for the live view with a new `:lsg/live-plugins` key in `logseq/config.edn`: a vector of manifest paths, relative to the garden's folder.
- The live view loads each listed plugin's browser module and stylesheets beside the first-party plugins, as `lsg publish --plugin` does on a published site.
- The live view refuses a listed path outside the garden, through a symlink or to a missing file, and a manifest with a `build` section, and shows the reason in the browser until `config.edn` or a page is saved.
- `lsg publish` and `lsg preview` ignore the key; they keep `--plugin` and `:lsg/plugins`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-web-view`: the view loads the site plugins `:lsg/live-plugins` lists, and refuses entries it cannot trust.

## Impact

- `crates/logseq-gardener-sdk/src/garden_settings.rs`: reads and checks `:lsg/live-plugins`.
- `crates/logseq-gardener-sdk/src/site/mod.rs`: a new `SiteOptions::refuse_build_commands` refuses a manifest with `build` in the same read that would run it.
- `crates/logseq-gardener-lsp/src/features/live/site.rs`: sets `SiteOptions::plugins` from the key and turns on that refusal.
- Docs: [lsg/How-To/Add-a-Site-Plugin](https://codekiln.github.io/logseq-gardener/lsg/How-To/Add-a-Site-Plugin/), [lsg/Ref/Plugin-Host-API](https://codekiln.github.io/logseq-gardener/lsg/Ref/Plugin-Host-API/), [lsg/Ref/Publish-Options](https://codekiln.github.io/logseq-gardener/lsg/Ref/Publish-Options/) and the plugins row of the Logseq Desktop in Neovim audit.

## Citations

- [My/Principle/Make it Obvious](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20it%20Obvious.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
