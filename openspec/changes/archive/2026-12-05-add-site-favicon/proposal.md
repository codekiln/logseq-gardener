# Proposal

## Why

A browser tab, a bookmark and a history entry show a site's icon beside its title. A published garden has none, so its tab shows the browser's blank page icon and readers cannot pick it out among other tabs ([Issue #965](https://github.com/codekiln/logseq-gardener/issues/965)). codekiln asked for icons on two published gardens, gitpa and the encode garden. Both are GitHub Pages project sites, served under a path such as `/gitpa/`, where a browser's automatic request for `/favicon.ico` reaches the owner's root site instead of the garden. Only a `<link rel="icon">` in each page reaches the garden's own file. A wrapper script could add the links after `lsg publish`, but each garden would repeat it, and `lsg` already owns every page's head. The close alternative was to widen `:lsg/install`; a tab icon is small and wanted by gardens that are not apps, so it gets its own key.

## What Changes

- A garden names its icon files with one top-level key in its own `logseq/config.edn`, such as `:lsg/favicon {:svg "assets/favicon.svg" :png "assets/favicon-32.png" :ico "assets/favicon.ico" :apple-touch-icon "assets/apple-touch-icon.png"}`. Each entry is optional; the map needs at least one. Logseq ignores the key.
- `lsg publish` checks each file, copies it unchanged to a fixed name at the site root (`favicon.ico`, `lsg-favicon.svg`, `lsg-favicon.png`, `lsg-apple-touch-icon.png`), and links it from the head of every full page with a relative URL.
- A bad key or file stops the build before it creates the output directory, with a message that names `logseq/config.edn`, the key and the problem.
- With `:lsg/install` also set and an `:apple-touch-icon` entry, the page carries one `apple-touch-icon` link, to the favicon entry's file. The manifest keeps its own icon.
- A garden without the key publishes the same files as before.
- Publishing help gains a section, and the documentation graph gains `lsg/Ref/Favicon Options`.

## Capabilities

### New Capabilities

- `site-favicon`: the `:lsg/favicon` key and its checks, the copied files, the head links and the documentation.

### Modified Capabilities

- `installable-gardens`: the head carries the favicon key's `apple-touch-icon` link in place of its own when both keys name one.

## Impact

- `logseq-gardener-sdk` gains a `favicon` module and reads the key in `garden_settings`; the publisher writes the files, the links and the reserved names under `--readable-urls`.
- `lsg publish help` gains a section. No new dependency. Pages of a garden without the key do not change.

## Citations

- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Make Illegal States Unrepresentable](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20Illegal%20States%20Unrepresentable.md)
- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
