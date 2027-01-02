## Decision

`host.provideStyle(style)` adds a plugin's CSS to the page in a `<style>` element of the plugin's own, as Logseq 0.10.15's `provideStyle` does, in the live web view. The host puts each plugin's styles just before the link to the garden's `custom.css`, or at the end of the head when the page has none, so the person's `custom.css` wins a tie with a plugin, as it does when Logseq starts. The styles stay while the plugin is loaded and go when the host unloads the plugin.

This differs from the issue, which expected plugin styles after `custom.css`. Logseq 0.10.15's code puts `custom.css` after the styles plugins provide while they load, as Context shows, and parity means following the app.

## Context

Logseq 0.10.15:

- `logseq.provideStyle(style)` sends the style to the host and returns the plugin ([LSPlugin.user.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.user.ts#L600-L603)).
- The host takes a string or `{ key, style }`, ignores a style that is empty or only spaces, and calls `setupInjectedStyle` with `data-injected-style` set to `<key>-<plugin id>` and `data-ref` set to the plugin id ([LSPlugin.core.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.core.ts#L289-L306)).
- `setupInjectedStyle` replaces the text of the element that has the same `data-injected-style`, and otherwise appends a new `<style>` to the head ([helpers.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/helpers.ts#L264-L289)). A call without a key adds a new element each time.
- The removal function goes on the plugin's dispose list, which runs when Logseq unloads the plugin, such as when the person turns it off ([LSPlugin.core.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.core.ts#L900-L953)).

Where `custom.css` lands:

- Logseq starts by loading plugins and only then starts the app: `plugin-handler/setup!` takes `handler/start!` as its callback ([core.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/core.cljs#L62-L63)), and calls it after `LSPluginCore.register` settles ([plugin.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/plugin.cljs#L793-L798)).
- `handler/start!` restores the graph and then calls `add-style-if-exists!` ([handler.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler.cljs#L79-L86)), which appends a `<link>` to `custom.css` at the end of the head ([util.cljc](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util.cljc#L1050-L1068)). Saving `custom.css` removes that link and appends it again ([ui.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/ui.cljs#L110-L121)).
- So a style a plugin provides as it loads comes before `custom.css`, and the person's rules win a tie. A style provided later, such as after a settings change, lands after `custom.css` until the person next saves `custom.css`. The order in Logseq depends on timing.

In `lsg`, a page's head links `lsg-site.css`, then the garden's `custom.css`, then the page's own built-in styles, such as the journals feed's. The live web view replaces the `custom.css` link in place when the file changes, or adds it right after `lsg-site.css` when the page had none. The manifest's `styles` already let a plugin ship fixed stylesheets, which the host appends at the end of the head.

## Goals / Non-Goals

**Goals:**

- A Logseq plugin's `provideStyle` calls work with the same arguments, and a plugin can ship the epic's first example: finished tasks without a line through.
- The person's `custom.css` keeps the last word over a plugin.

**Non-Goals:**

- `provideUI` and `registerUIItem`, which draw a plugin's buttons and panels. They can follow in their own issues and use these styles.
- Moving the manifest's `styles` links. They keep their place at the end of the head, and a plugin that needs `custom.css` to win can move its rules into `provideStyle`.

## Decisions

### Just before `custom.css`, every time

The host inserts each new style element before the page's `custom.css` link, after any styles already provided, so the styles keep the order the plugins provided them in. A page without `custom.css` gets the plugin styles at the end of the head. When the person creates `custom.css` while the live view is open, the view adds its link right after `lsg-site.css`, before the plugin styles. A reload puts it after them again. A keyed call that replaces a style changes only the element's text, so the element keeps its place, as in Logseq.

Logseq's own order depends on when a plugin calls `provideStyle`. A fixed order is easier to predict, and taking the order Logseq gives at start keeps the person's choice over a plugin's. Everything `custom.css` can restyle, a plugin can too, because both come after `lsg-site.css`.

The alternative, at the end of the head, as the issue proposed, would let a plugin override the person's `custom.css`, which Logseq does only for styles provided after start.

### In the live module, not the shared host

The call needs nothing from Neovim, so it could serve published sites too. But the shared host module, which every published page with plugins loads, has a size budget of 4 KB gzip in `docs/parity/budgets.toml`, and it was already close to that limit. An earlier version of this change put the call there and failed the budget in CI. The live view's own module has no such budget, so the call goes there, through `extend`, the hook that already adds the settings and message calls. The issue asks only for the live view. A published site's plugin can still restyle the page with the manifest's `styles`, or add a `<style>` to `host.document` itself.

### The element names its plugin and key

Each element carries `data-lsg-plugin-style="<plugin id>"`, and `data-lsg-style-key="<key>"` when the call has a key, so a person can find a plugin's styles in the browser's inspector, and the host finds a keyed style within one plugin's styles only, as Logseq's `<key>-<plugin id>` does. The live module keeps the elements in the plugin's state and adds one function to the plugin's list of removers, the list the shared host empties with its regions and listeners, when `setup` throws and when the page unloads.

### Shapes match Logseq's

A style that isn't a string or is only spaces adds nothing, as in Logseq. `provideStyle` returns the host, as Logseq returns the plugin. The host's `apiVersion` stays `1`, as for every new member.

## Risks / Trade-offs

- [A plugin expects to override `custom.css`] → It can raise its selectors' specificity or use `!important`; the design records why the person's file wins.
- [A plugin calls `provideStyle` without a key on every page change] → Each call adds an element, as in Logseq; the reference page tells plugin authors to pass a key for a style they change.
- [A manifest stylesheet and a provided style disagree] → The manifest stylesheet, at the end of the head, wins a tie. The reference page says so.

## Migration Plan

None. The call is new.
