## Decision

A live view plugin keeps its settings where Logseq 0.10.15 keeps them, `~/.logseq/settings/<plugin id>.json`, and uses Logseq's four calls on the host: `useSettingsSchema`, `settings`, `updateSettings` and `onSettingsChanged`. `lsg lsp` reads and writes the file through a new route, `/_lsg/live/settings`: it answers the file's text with a tag, writes new text only when the file still has the tag the browser read, and answers a browser that waits for the next change. The browser host loads a plugin's settings before `setup`, writes a schema's defaults into the file as Logseq does, and keeps one waiting request per page for the plugins that listen for changes.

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

The browser can't reach `~/.logseq`, so `lsg lsp` reads and writes it. A new module, `live/settings.rs`, holds the file logic, and `http.rs` gains one route. The route serves only ids from the manifests `:lsg/live-plugins` lists, read at each request, so a page can't name any other file in `~/.logseq/settings`. A manifest id is lower-case letters, digits and hyphens, so the id is safe as a file name. `:lsg/plugins`' first-party plugins keep no settings, as the issue asks: a read leaves them out of the answer, so the host loads every plugin the same way without an error in the console, and a write for one is refused.

### Merge in the browser, write only over what was read

`updateSettings` merges the attrs into the settings the host read, writes the result with `JSON.stringify(settings, null, 2)`, as Logseq does, and sends the text with the tag of the file it read. The server writes the text only when the file still has that tag; otherwise it answers with the file's new text and tag, and the host merges again and resends. Two plugins or two tabs that update at once then both land. Merging in the browser keeps the file's keys in the order the person or Logseq wrote them, because the server's JSON library sorts an object's keys when it writes one. The server checks that the text is a JSON object and writes it to a temporary file beside the target, then renames it over the target, so Logseq never reads half a file. A target that is a symbolic link, such as one into a dotfiles repository, is written where it links, so the link stays. A lock file in the folder holds the check and the write together across `lsg lsp` processes, since each Neovim can have its own. A file that holds no JSON object stays as it is: the update settles as `unreadable` instead of replacing the person's text.

### Write a schema's defaults as Logseq does

Logseq saves its settings after `useSettingsSchema` merges the defaults, so the file lists every setting and a person can find them there. `lsg` does the same: `useSettingsSchema` writes the defaults the file lacks, in the background, through the same path `updateSettings` takes. Logseq also writes `disabled`, which marks a plugin turned off in Logseq; `lsg` leaves that key to Logseq.

### One waiting request per page, only for plugins that listen

A change made outside the browser reaches plugins through a long poll, which the host starts once a plugin calls `onSettingsChanged`: the host sends `GET /_lsg/live/settings?ids=…&tags=…` with a tag for each file it knows, and the server answers when a file's tag differs, or after 25 seconds with nothing changed. The tag is a hash of the file's bytes, or `none` for a missing file. One request covers every listening plugin on the page, and a page whose plugins don't listen holds none, because a browser opens only a few connections to one host and each tab's event stream holds one already. The server checks the files every quarter second while a request waits, which costs one small read per file and stays within the live view's own thread for that connection. The site thread's garden watcher watches only the garden, and adding a folder outside the garden to it would touch the code the sibling live-view changes edit.

An update's answer carries the new tag, so the waiting request doesn't report the plugin's own change twice.

### Calls mirror Logseq's shapes

`host.settings` is a property, as `logseq.settings` is, and reads a frozen copy, so one plugin can't change what another reads. `useSettingsSchema` returns the host for chaining, as Logseq returns `this`. `updateSettings` returns a promise, where Logseq returns nothing, so a plugin can tell when the file is written; ignoring it works as in Logseq.

## Risks / Trade-offs

- [A plugin in `:lsg/live-plugins` shares an id with a different Logseq plugin] → They share a file, as two Logseq plugins with one id would. The manifest's id is the plugin author's choice, and matching ids is what lets settings carry over.
- [A quarter-second check while a page is open] → It reads only the files of plugins that listen, and stops when the browser leaves the page.
- [A tab holds a second open connection while a plugin listens] → Several such tabs can use up the browser's connections to the view; a later change could carry settings on the event stream instead.
- [`disabled` in the file] → `lsg` keeps the key as it is and loads the plugin anyway, since `:lsg/live-plugins` is where a garden turns plugins on.

## Migration Plan

None. The calls and the route are new.

## Open Questions

None.
