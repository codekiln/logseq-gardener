## Decision

A garden names its own site plugins for the live view in `logseq/config.edn`, with a vector of manifest paths under the new key `:lsg/live-plugins`:

```clojure
:lsg/live-plugins ["plugins/scratch-clear/lsg-plugin.json"]
```

Each path is relative to the garden's folder and must name a regular file inside it, with no `..`, no absolute path and no symlink on the way. The live view loads each manifest's browser module and stylesheets, as `lsg publish --plugin` does, and refuses a manifest with a `build` section, because the view would run its program on the person's machine each time it prepares the garden. `lsg publish` and `lsg preview` ignore the key.

The live view trusts the garden's own files: a plugin runs because the garden's config names it and its code sits in the garden's folder, where the person keeps and reviews it with the pages.

## Context

[PR #2135 · site plugins follow live page changes](https://github.com/codekiln/logseq-gardener/pull/2135) made the live view load the first-party plugins that `:lsg/plugins` turns on, and gave plugins `host.edit`, which changes a block in the Neovim buffer. The OpenSpec change `live-plugin-host-api` left a garden's own plugins out on purpose: first-party plugins ship inside `lsg` and are reviewed with it.

`site::run` in `crates/logseq-gardener-lsp/src/features/live/site.rs` prepares the garden with `SiteOptions` from `local_options()`, so `plugins` is always empty. One `lsg lsp` server serves every Neovim that edits the garden, and the view starts once, for whichever editor runs `:Lsg live` first. The server watches `pages/`, `journals/` and `logseq/config.edn`, and prepares the garden again after any of them changes on disk.

[Issue #2138 · Redraw pages that first-party plugins contribute to in the live view](https://github.com/codekiln/logseq-gardener/issues/2138), in [PR #2146](https://github.com/codekiln/logseq-gardener/pull/2146), changes how `render_text` redraws pages that build plugins contribute to. This change adds no build plugin to the live view, so the two changes touch different code.

## Goals / Non-Goals

**Goals:**

- The How To's Clear-button example runs in the live view and empties a `Scratch:` block in the buffer.
- A person can see which code runs by reading one key in the garden's config.
- A mistake in the key or a manifest names the file and the problem, and doesn't stop the other pages from showing.

**Non-Goals:**

- Running build commands in the live view. A plugin's build step still runs only under `lsg publish --plugin`.
- Reading `:lsg/live-plugins` in `lsg publish` or `lsg preview`. A later change can let the publisher read a garden's plugin list once it decides how far to trust build commands a garden names.
- Language server warnings on `:lsg/live-plugins` in `config.edn`. The live view reports problems in the browser.
- Loading a changed plugin module without a save. The view reads plugin files when it prepares the garden.

## Decisions

### A garden setting, not a Neovim option

The list lives in `logseq/config.edn`, beside `:lsg/plugins`. The plugins belong to the garden, as its pages do, and one server serves every Neovim editing the garden, so the list must not depend on which editor opened the view first.

Alternative: an option in `require("lsg").setup()` or an argument to `:Lsg live`. Logseq installs plugins per person, not per graph, so this would match Logseq more closely. But the first editor's list would win for every editor sharing the server, and the plugin code would live outside the garden it edits.

### A key for the live view alone

The key is `:lsg/live-plugins`, not a general `:lsg/site-plugins`. Its name says where it applies, so a person reading `config.edn` knows that publishing is unchanged and no program runs at build time.

Alternative: one key that `lsg publish`, `lsg preview` and the live view all read. It saves listing a plugin twice, but it would let a cloned garden run build commands on the machine of whoever publishes it, which needs its own decision.

### Paths inside the garden, checked like a manifest's own files

Each entry is a string, relative to the garden's folder, written with `/`, with no `..`, passing through no symlink and naming a regular file. These are the rules a manifest already applies to its module and stylesheets. They keep the code that runs in the garden's own folder, where it is versioned and reviewed with the pages.

Alternative: allow any path, as `--plugin` does. On the command line the person names the path each time; in a config file the path is easy to miss, so it should not reach outside the garden.

### Refuse a manifest with `build`

The live view prepares the garden again after each save, so a build command would run on every save without the person asking for it. A manifest with `build` stops the preparation with a message that says the live view runs no build step and that `lsg publish --plugin` does. The check is a `SiteOptions::refuse_build_commands` switch that the SDK applies to the manifests it has just read, the same read that would start the command, so a manifest rewritten after an earlier check, such as by `git pull`, still can't run one.

Alternative: load the module and skip the build step. The module would then read metadata the build never made, and fail in a way that is hard to trace back.

### Report problems as a preparation failure

A bad key or manifest fails the preparation the way a bad `:lsg/plugins` does today: the server logs the reason, each browser shows `cannot prepare the garden: <reason>`, and the view tries again after `config.edn` or a page changes on disk. The reason names `logseq/config.edn` or the manifest path.

## Risks / Trade-offs

- [A cloned garden's plugin runs when the person opens the live view] → The code is in the garden's folder and the key names it. The plugin runs only in the browser on `127.0.0.1`, and `host.edit` changes only the buffer of the page it shows, which the person sees and saves. The How To says to review a garden's plugins before opening its live view.
- [A changed module doesn't show until the next preparation] → The How To says to save a page or `config.edn` to load the new code.

## Migration Plan

None. A garden without `:lsg/live-plugins` gets the same live view as before.

## Open Questions

None.
