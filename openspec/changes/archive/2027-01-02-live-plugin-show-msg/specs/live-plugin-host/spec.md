## ADDED Requirements

### Requirement: A plugin's messages

In the live web view, the host SHALL provide `host.showMsg(content, status, options)` and `host.closeMsg(key)`, as Logseq 0.10.15's `logseq.UI.showMsg` and `closeMsg` ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L883-L890), [`ui.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/sdk/ui.cljs#L17-L36)). `showMsg` SHALL show `content` in a notice of the live view's notice stack, styled by `status`: `success` when `status` is missing, or `warning`, `error`, or any other string, which draws as information. `options` MAY hold `key`, a string, and `timeout`, a number of milliseconds. The notice SHALL close itself as Logseq's `notification/show!` closes one ([`notification.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/notification.cljs#L17-L39)): after `timeout` milliseconds when `timeout` is a positive number, never when `timeout` is `0`, and with no timeout after 2 seconds, except that an `error` notice with no timeout stays until the person closes it. A call whose `key` names a notice on screen SHALL replace that notice's content and status in place and start its timeout again. `showMsg` SHALL answer with a promise of the notice's key: `key` when the call gave one, and otherwise a new key no other notice has. `closeMsg(key)` SHALL close the notice with that key, and SHALL do nothing for a key no notice has or a key that is not a string.

Content that is not a string SHALL be drawn as the string JavaScript makes of it, and no content SHALL ever be drawn as HTML. Content that starts with `[:`, which Logseq reads as Hiccup and draws as HTML, SHALL show as its text.

The host SHALL NOT close a plugin's notices when the plugin's `setup` throws, as Logseq leaves a plugin's notifications on screen.

This decides no page `lsg` knows, so the page cases of Logseq parity don't apply: a message names no page.

#### Scenario: A success message closes itself

- **WHEN** a plugin calls `host.showMsg('Copied 3 blocks')`
- **THEN** a success notice with the text `Copied 3 blocks` shows at the top right, the call answers with a key, and the notice closes after 2 seconds

#### Scenario: An error stays until closed

- **WHEN** a plugin calls `host.showMsg('No tasks found', 'error')`
- **THEN** an error notice with the role `alert` shows and is still there after 3 seconds, and the person's click on its close button removes it

#### Scenario: A timeout of 0 keeps the notice

- **WHEN** a plugin calls `host.showMsg('Syncing', 'warning', { timeout: 0 })`
- **THEN** the warning notice is still there after 3 seconds

#### Scenario: A key replaces and closes a notice

- **WHEN** a plugin calls `host.showMsg('Syncing 1 of 3', 'success', { key: 'sync', timeout: 0 })`, then `host.showMsg('Syncing 2 of 3', 'success', { key: 'sync', timeout: 0 })`, and then `host.closeMsg('sync')`
- **THEN** both calls answer `sync`, one notice shows `Syncing 2 of 3` after the second call, and no notice shows after `closeMsg`

#### Scenario: Content is text

- **WHEN** a plugin calls `host.showMsg('<b>bold</b>')` and `host.showMsg('[:p "hello"]')`
- **THEN** the notices show the text `<b>bold</b>` and `[:p "hello"]`, and the stack holds no `b` or `p` element from either call
