// The live web view's part of the plugin host. The host imports this module before it sets up
// plugins on a page whose metadata names it, and receives `edit`, `insert`, `remove` and `text` for the host
// object, `command` for `host.registerSlashCommand`, and the page version that block names carry. live.js, the view's own script, applies each change
// from Neovim and calls `changed` with the blocks it replaced, removed and added; this module
// turns them into `onPageChanged` events. lsg/Ref/Plugin-Host-API, in
// logseq-gardener-docs/pages/lsg___Ref___Plugin-Host-API.md, documents the API.
const freeze = Object.freeze;

export default (host) => {
  const view = window.logseqGardenerLive;
  // The signal of each block a change event named, by the block's element.
  const signals = new Map();
  const end = (element) => {
    signals.get(element)?.abort();
    signals.delete(element);
  };
  const signalFor = (element) => {
    const controller = new AbortController();
    signals.set(element, controller);
    return controller.signal;
  };
  // The `/` commands plugins added to the block editor's menu, in the order they were added.
  const commands = [];
  addEventListener('pagehide', (event) => {
    if (event.persisted) return;
    for (const controller of signals.values()) controller.abort();
    signals.clear();
    commands.length = 0;
  });
  // A plugin that listens for adoption and not for changes needs a new <main> after a change.
  const adoptsOnly = (state) => state.listeners.size > 0 && state.changes.size === 0;

  window.logseqGardenerLiveHost = {
    whole: () => host.active.some(adoptsOnly),
    // The labels of the plugins' `/` commands, which the block editor's menu asks about.
    commands: () => commands.map((command) => command.label),
    // Run the `/` command at `index`, if it still has `label`, with the name of the block that
    // holds `element`, once the page shows the block's saved text.
    runCommand(index, label, element) {
      const command = commands[index];
      if (command?.label !== label) return;
      const block = host.block(element);
      if (!block) return console.warn(`lsg plugin ${command.state.plugin.id}: no block to run "${label}" on`);
      host.call(command.state, command.run, freeze({ block }));
    },
    // The page metadata a change altered, which plugins read from their next adoption on.
    page: (meta) => host.page(meta),
    changed({ old, version, all, replaced, changes }) {
      if (all) {
        for (const controller of signals.values()) controller.abort();
        signals.clear();
      }
      if (replaced) {
        host.redraw();
        for (const state of host.active) if (adoptsOnly(state)) host.adopt(state);
      }
      const blocks = [];
      for (const { change, from, to } of changes) {
        if (from) end(from);
        let block = host.block(to ?? from);
        if (!block) continue;
        if (!to) block = freeze({ ...block, version: block.line ? old : null });
        blocks.push(freeze({ block, change, element: to, signal: to ? signalFor(to) : AbortSignal.abort() }));
      }
      const event = freeze({ page: host.current(), main: host.main(), version, blocks: freeze(blocks) });
      for (const state of host.active) for (const listener of state.changes) host.call(state, listener, event);
    },
  };

  // A name's current line and version: a `uuid` follows the block to its line in the page
  // the browser shows, and a name without one holds only for its own version.
  const resolve = (block) => {
    let { uuid = null, line = null, version = null } = block ?? {};
    if (uuid) {
      const item = document.querySelector(`li[data-lsg-line] > [id="block-${CSS.escape(uuid)}"]`)?.parentElement;
      line = item?.dataset.lsgLine ? Number(item.dataset.lsgLine) : null;
      version = view.version;
    }
    return { uuid, line, version };
  };
  // Read a block's own text from the Neovim buffer, unsaved changes included: the text `edit`
  // replaces. The name that comes back has no `uuid`, so it holds only for the version read,
  // and an edit with it after anyone changed the page settles as stale instead of
  // overwriting their typing.
  const text = async (block) => {
    const { line, version } = resolve(block);
    const missing = (reason) => freeze({ found: false, reason });
    if (!line || version < view.version) return missing('stale');
    const query = new URLSearchParams({ source: view.source, line: String(line), version: String(version) });
    const answer = await fetch('/_lsg/live/block?' + query, { cache: 'no-store', headers: { 'X-Lsg-Live-Token': view.token } })
      .then((response) => (response.ok || response.status === 409 ? response.json() : { result: 'refused' }))
      .catch(() => ({ result: 'refused' }));
    if (typeof answer.text !== 'string') return missing(answer.result === 'refused' ? 'refused' : 'stale');
    return freeze({ found: true, content: answer.text, block: freeze({ uuid: null, line, version }) });
  };

  const settle = (result) => freeze({ landed: false, reason: result === 'refused' || result === 'timeout' ? result : 'stale' });
  // Send an edit of the named block to the live view's server, which asks Neovim and answers
  // once Neovim's next change shows whether it landed, or after its time limit. Neovim drops
  // an edit made against an older version, so it is not sent. A name from a newer version,
  // such as the one a landed edit returns before the page update arrives, goes to the
  // server, which knows the latest version.
  const send = async (block, fields) => {
    const { uuid, line, version } = resolve(block);
    if (!line || version < view.version) return { uuid, result: 'stale' };
    const answer = await fetch('/_lsg/live/edit', {
      method: 'POST',
      cache: 'no-store',
      headers: { 'X-Lsg-Live-Token': view.token, 'Content-Type': 'application/json' },
      body: JSON.stringify({ source: view.source, line, version, ...fields }),
    }).then((response) => response.json()).catch(() => ({ result: 'refused' }));
    return { uuid, ...answer };
  };
  // Replace a block's own text.
  const edit = async ({ block, content } = {}) => {
    if (typeof content !== 'string') return settle('stale');
    const answer = await send(block, { content });
    if (answer.result !== 'landed') return settle(answer.result);
    return freeze({ landed: true, block: freeze({ uuid: answer.uuid, line: answer.line, version: answer.version }) });
  };
  // Add a block holding `content` where Logseq's insertBlock puts it: the last child, the
  // first child with `before`, the next sibling with `sibling`, and the previous one with both.
  const insert = async ({ block, content, sibling = false, before = false } = {}) => {
    if (typeof content !== 'string') return settle('stale');
    const answer = await send(block, { content, action: 'insert', sibling: Boolean(sibling), before: Boolean(before) });
    if (answer.result !== 'landed') return settle(answer.result);
    const uuid = /^id:: *(\S+) *$/m.exec(content)?.[1] ?? null;
    return freeze({ landed: true, block: freeze({ uuid, line: answer.line, version: answer.version }) });
  };
  // Remove a block with its children, as Logseq's removeBlock does.
  const remove = async ({ block } = {}) => {
    const answer = await send(block, { content: '', action: 'remove' });
    return answer.result === 'landed' ? freeze({ landed: true }) : settle(answer.result);
  };

  // Add a command to the block editor's `/` menu, as Logseq's registerSlashCommand does with a
  // callback. Logseq's other form, a list of editor steps, registers nothing.
  const command = (state, label, callback) => {
    if (typeof label !== 'string' || !label || typeof callback !== 'function') return () => {};
    // A rejected promise from an async callback is logged as a thrown error is.
    const run = (value) => Promise.resolve(callback(value)).catch((error) => console.warn(`lsg plugin ${state.plugin.id}:`, error));
    const entry = { label, run, state };
    commands.push(entry);
    return () => {
      const at = commands.indexOf(entry);
      if (at >= 0) commands.splice(at, 1);
    };
  };

  return { edit, insert, remove, text, command, version: () => view.version };
};
