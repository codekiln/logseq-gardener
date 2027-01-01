## Decision

A live view plugin keeps its settings where Logseq 0.10.15 keeps them, `~/.logseq/settings/<plugin id>.json`, and uses Logseq's four calls on the host: `useSettingsSchema`, `settings`, `updateSettings` and `onSettingsChanged`. `lsg lsp` owns the file: a new route, `/_lsg/live/settings`, reads it, merges an update into it, and answers a browser that waits for the next change. The browser host loads a plugin's settings before `setup` and keeps one waiting request per page for every plugin's file.

## Context

Logseq 0.10.15 gives each plugin a `PluginSettings` object ([LSPlugin.core.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.core.ts#L70-L135)):

- It loads `~/.logseq/settings/<id>.json` before the plugin's `main` runs, creating the file as `{}` when missing ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L330-L336), [plugin.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/plugin.cljs#L539-L560)).
- `useSettingsSchema(schema)` puts each item's `default` under its `key` where the settings lack the key (`mergeSettingsWithSchema` in [helpers.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/helpers.ts#L542-L555)).
- `updateSettings(attrs)` merges with `deepMerge`, which merges objects and replaces arrays ([helpers.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/helpers.ts#L55-L58)), then saves the whole object with `JSON.stringify(data, null, 2)`.
- `onSettingsChanged(cb)` calls `cb(settings, previous)` after each change Logseq itself makes. Logseq doesn't watch the file, so an edit made outside Logseq shows only after a restart.

The live view's plugin host already asks `lsg lsp` for other pages and block text with the view's token (`/_lsg/live/page`, `/_lsg/live/block`). The server reads `:lsg/live-plugins` with `read_live_plugins` and each manifest with `read_manifest`.

## Goals / Non-Goals

**Goals:**

- A Logseq plugin's settings code runs in the live view with the same four calls.
- A person moving from Logseq keeps the settings they chose, and a change from either program reaches the other.

**Non-Goals:**

- A form that draws a plugin's schema, as Logseq's plugin settings panel does. It can follow in its own issue now that the calls are settled.

## Decisions

### The server owns the file

The browser can't reach `~/.logseq`, so `lsg lsp` reads and writes it. A new module, `live/settings.rs`, holds the file logic, and `http.rs` gains one route. The route serves only ids from the manifests `:lsg/live-plugins` lists, read at each request, so a page can't name any other file in `~/.logseq/settings`. A manifest id is lower-case letters, digits and hyphens, so the id is safe as a file name. `:lsg/plugins`' first-party plugins keep no settings, so the route leaves them out, as the issue asks.

### Merge on the server

`updateSettings` sends the attrs, and the server reads the file, merges, and writes it, under one lock. Two plugins or two tabs that update at once then both land, where a merge in the browser would let the later write drop the earlier one. The write goes to a temporary file beside the target and is renamed over it, so Logseq never reads half a file. A file that holds no JSON object stays as it is: the update settles as `unreadable` instead of replacing the person's text.

### Leave defaults out of the file

Logseq writes the schema's defaults into the file when a plugin loads. `lsg` keeps them in `host.settings` only, so the file holds what the person or the plugin chose, and a default a later plugin version changes still takes effect. Logseq writes them anyway the next time it loads the plugin, so the two programs still agree.

### One waiting request per page

A change made outside the browser reaches plugins through a long poll: the host sends `GET /_lsg/live/settings?ids=…&tags=…` with a tag for each file it knows, and the server answers when a file's tag differs, or after 25 seconds with nothing changed. The tag is a hash of the file's bytes. One request covers every plugin on the page, because browsers open only six connections to one host and the view's event stream holds one already. The server checks the files every quarter second while a request waits, which costs one small read per file and stays within the live view's own thread for that connection. The site thread's garden watcher watches only the garden, and adding a folder outside the garden to it would touch the code the sibling live-view changes edit.

An update's answer carries the new tag, so the waiting request doesn't report the plugin's own change twice.

### Calls mirror Logseq's shapes

`host.settings` is a property, as `logseq.settings` is, and reads a frozen copy, so one plugin can't change what another reads. `useSettingsSchema` returns the host for chaining, as Logseq returns `this`. `updateSettings` returns a promise, where Logseq returns nothing, so a plugin can tell when the file is written; ignoring it works as in Logseq.

## Risks / Trade-offs

- [A plugin in `:lsg/live-plugins` shares an id with a different Logseq plugin] → They share a file, as two Logseq plugins with one id would. The manifest's id is the plugin author's choice, and matching ids is what lets settings carry over.
- [A quarter-second check while a page is open] → It reads only the listed plugins' files, and stops when the browser leaves the page.
- [`disabled` in the file] → Logseq writes `disabled` to mark a plugin turned off. `lsg` keeps the key as it is and loads the plugin anyway, since `:lsg/live-plugins` is where a garden turns plugins on.

## Migration Plan

None. The calls and the route are new.

## Open Questions

None.
