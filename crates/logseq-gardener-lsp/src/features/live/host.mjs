// The live web view's part of the plugin host. The host imports this module before it sets up
// plugins on a page whose metadata names it, and receives `edit` for the host object and the
// page version that block names carry. live.js, the view's own script, applies each change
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
  addEventListener('pagehide', (event) => {
    if (event.persisted) return;
    for (const controller of signals.values()) controller.abort();
    signals.clear();
  });
  // A plugin that listens for adoption and not for changes needs a new <main> after a change.
  const adoptsOnly = (state) => state.listeners.size > 0 && state.changes.size === 0;

  window.logseqGardenerLiveHost = {
    whole: () => host.active.some(adoptsOnly),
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

  const settle = (result) => freeze({ landed: false, reason: result === 'refused' || result === 'timeout' ? result : 'stale' });
  // Ask Neovim to replace a block's own text. The live view's server sends the edit and answers
  // once Neovim's next change shows whether it landed, or after its time limit.
  const edit = async ({ block, content } = {}) => {
    let { uuid = null, line = null, version = null } = block ?? {};
    if (uuid) {
      const item = document.querySelector(`li[data-lsg-line] > [id="block-${CSS.escape(uuid)}"]`)?.parentElement;
      line = item?.dataset.lsgLine ? Number(item.dataset.lsgLine) : null;
      version = view.version;
    }
    // Neovim drops an edit made against an older version, so it is not sent. A name from a
    // newer version, such as the one a landed edit returns before the page update arrives,
    // goes to the server, which knows the latest version.
    if (!line || version < view.version || typeof content !== 'string') return settle('stale');
    const answer = await fetch('/_lsg/live/edit', {
      method: 'POST',
      cache: 'no-store',
      headers: { 'X-Lsg-Live-Token': view.token, 'Content-Type': 'application/json' },
      body: JSON.stringify({ source: view.source, line, version, content }),
    }).then((response) => response.json()).catch(() => ({ result: 'refused' }));
    if (answer.result !== 'landed') return settle(answer.result);
    return freeze({ landed: true, block: freeze({ uuid, line: answer.line, version: answer.version }) });
  };

  return { edit, version: () => view.version };
};
