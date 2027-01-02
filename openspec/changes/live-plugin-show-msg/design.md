**Decision:** `live.js` owns one notice stack, fixed at the top right, and exposes `showMsg` and `closeMsg` on `window.logseqGardenerLive`, the object the live host module already reads. The host module adds `host.showMsg` and `host.closeMsg` to each live plugin's host object, answering with a promise of the key, as Logseq's call does across its plugin frame. The view's own results that belong to no block, and the template form's "Template already exists!", use the same stack. Content is always drawn as text; Hiccup is left out.

## Context

Logseq 0.10.15's `-show_msg` turns `key` into the notification's id and calls `notification/show!` with `clear?` set unless `timeout` is `0`; `show!` closes the notification after `timeout`, or 2 seconds, unless the status is `:error` with no timeout ([`ui.cljs` in the SDK](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/sdk/ui.cljs#L17-L36), [`notification.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/notification.cljs#L17-L39)). Its `notification` component draws each one with an icon for `:success`, `:warning`, `:error` or information, the content, a close button, and a Clear all button when more than one shows ([`ui.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/ui.cljs#L246-L327)).

The live view has no such stack. `live.js`'s `notice(text)` keeps one box at the top of `<main>` for lasting states, the wait for a save and a lost connection, and `report(null, result)` borrows that box for six seconds for a result with no block. The template form draws "Template already exists!" inside itself, with a comment that says the view has no toasts.

The live host module (`host.mjs` in the live feature) builds the live members of the host; [Issue #2447](https://github.com/codekiln/logseq-gardener/issues/2447) added its settings calls through `settingsOn`, so the SDK's `host.mjs`, which has a gzip budget of 4 KB in `docs/parity/budgets.toml`, grows by one call.

## Goals / Non-Goals

**Goals:**

- A Logseq plugin's `showMsg` and `closeMsg` calls port unchanged: same arguments, same closing rules, same key answer.
- The live view's own one-off results read as notices, where a Logseq user looks for them.

**Non-Goals:**

- Drawing Hiccup content as HTML.
- The published host: a published page offers no edit, so a plugin there has little to report, and the notices live in `live.js`.
- Logseq's enter and exit animations.

## Decisions

### The stack lives in live.js

The view's own results need the stack whether or not any plugin loads, and `live.js` loads on every live page while the host module loads only with plugins. So `live.js` draws the stack and puts `showMsg(content, status, options)` and `closeMsg(key)` on `window.logseqGardenerLive`, as it already puts `focus` and `ownKeys` there for the host module.

Alternative considered: the stack in the host module. Rejected because the view's own results would then depend on a plugin being loaded.

### The host members come from the live module

The host module's `settingsOn` becomes `extend`, which adds the settings calls and the two message calls to a plugin's host object before it is frozen. The SDK's host calls `live?.extend(...)` in place of `live?.settingsOn(...)`, so the published host's script doesn't grow. `host.showMsg` wraps the view's answer in `Promise.resolve`, because Logseq's call answers with a promise and a ported plugin may call `.then` on it.

### Replacing a keyed notice starts its timeout again

In Logseq, a replaced notification keeps the first call's timer, so the replacement can close early. The live view clears the old timer and starts the new call's, so a plugin that reports progress under one key sees each step for its full time. No plugin can depend on the early close, since its timing depends on when the first call ran.

### Content is text; Hiccup is left out

Logseq reads content that starts with `[:` with SCI, a Clojure interpreter, and draws the result. The browser has no Hiccup reader, and adding one for notices isn't worth its size. The text still shows, so the person still gets the plugin's message, with its brackets. Drawing every message as text also means a plugin's message can't add markup or scripts to the page.

### Which of the view's messages move

`report(null, …)` results are one-off, so they become `warning` notices with the six seconds they had. The wait for a save and a lost connection describe the page until they change, so they stay in the box above the page. Results beside a block stay beside it, where the person is looking. "Template already exists!" becomes an `error` notice with no timeout, as Logseq shows it.

### Logseq parity rule

A message names no page, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [A notice at the top right can cover the site's header buttons.] → Notices are narrow, have a close button, and most close themselves.
- [The sibling change for plugin styles, [Issue #2490](https://github.com/codekiln/logseq-gardener/issues/2490), may change the same published Host API requirement.] → This delta carries the whole requirement, so whichever change syncs second merges both lists.

## Migration Plan

No migration. The host API stays at version `1`; a plugin that doesn't call the new members works as before.
