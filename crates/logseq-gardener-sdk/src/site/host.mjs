// The plugin host, API version 1. Pages of a site built with --plugin import this module after
// first paint. It loads plugins, owns same-document navigation and calls plugins in this order:
// prepare the next page, abort the old page's signal, swap <main>, run lsg's page initializers,
// notify plugins and fill their {{renderer}} slots, then reveal the fragment. In the live web
// view, whose page metadata names a live module, the host imports that module first, which adds
// the live view's calls to the host object, reads each plugin's settings before its setup and
// delivers page changes; there the host leaves navigation to the browser. lsg/Ref/Plugin-Host-API, in
// logseq-gardener-docs/pages/lsg___Ref___Plugin-Host-API.md, documents the API.
// The build trims each line and drops comment lines, so end every statement with a semicolon.
const PLUGINS = __LSG_PLUGINS__;
const doc = document;
const base = new URL('./', import.meta.url);
const read = (d) => {
  try {
    return JSON.parse(d.querySelector('script[data-lsg-page]').textContent);
  } catch {
    return null;
  }
};
const warn = (id, problem) => console.warn(`lsg plugin ${id}:`, problem);
const hold = (o) => Object.freeze(o);
let page = read(doc);
let controller = new AbortController();
let path = location.pathname;
let serial = 0;
let live = null;
const loaded = new Set();
const active = [];
// lsg's per-page setup. Each script installs its document listeners once and exposes a function
// that sets up a new <main>; window.logseqGardenerPage(init) adds more.
const inits = [
  (m) => window.logseqGardenerInitProperties?.(m),
  (m) => window.logseqGardenerInitOutline?.(m),
  (m) => window.logseqGardenerInitReferences?.(m),
  (m) => {
    if (window.logseqGardenerAllPages) window.logseqGardenerAllPages.init(m);
    else if (m.querySelector('.all-pages')) doc.head.append(Object.assign(doc.createElement('script'), { src: new URL('lsg-all-pages.js', base).href }));
  },
  (m) => window.logseqGardenerInitTheme?.(m),
  (m) => window.logseqGardenerInitQueries?.(m),
  (m) => window.logseqGardenerInitSidebar?.(m),
  (m) => {
    const feed = m.querySelector('[data-lsg-journals]');
    if (!feed) return;
    if (window.logseqGardenerInitJournals) window.logseqGardenerInitJournals(m);
    else doc.head.append(Object.assign(doc.createElement('script'), { src: feed.dataset.lsgJournals }));
  },
];
const main = () => doc.querySelector('main');
const run = (init) => {
  try {
    init(main(), controller.signal);
  } catch (error) {
    console.error(error);
  }
};
window.logseqGardenerPage = (init) => {
  inits.push(init);
  run(init);
};
const current = () => hold({ id: page.id, title: page.title, url: page.url });
// Each plugin's page signal is its own, so the live view can call one plugin again alone.
const adoption = (state) => hold({
  page: current(),
  main: main(),
  revision: page.revision,
  metadata: hold({ ...page.plugins?.[state.plugin.id] }),
  signal: state.ac.signal,
});
const call = (state, listener, value = adoption(state)) => {
  try {
    listener(value);
  } catch (error) {
    warn(state.plugin.id, error);
  }
};
// The {{renderer}} slots the renderer drew in `root`, and a slot's arguments.
const slotsIn = (root) => [...root?.querySelectorAll('span.lsg-renderer') ?? []];
const slotArguments = (element) => {
  try {
    const list = JSON.parse(element.dataset.lsgRenderer);
    return Array.isArray(list) ? list.map(String) : [];
  } catch {
    return [];
  }
};
// Call a plugin's onMacroRendererSlotted listeners for each slot in `elements`. A slot's signal
// ends with the plugin's page signal, and in the live view also when the slot's block changes.
const fill = (state, elements, listeners = state.slots) => {
  if (!listeners.size) return;
  for (const element of elements) {
    const signal = live ? AbortSignal.any([state.ac.signal, live.slotSignal(element)]) : state.ac.signal;
    const value = hold({ element, arguments: hold(slotArguments(element)), block: block(element), page: current(), signal });
    for (const listener of [...listeners]) call(state, listener, value);
  }
};
// Abort a plugin's page signal and call its onPageAdopted listeners on the current page, then
// its slot listeners, unless the live view fills the slots from a change itself. A slot
// listener registered during the adoption waits for this fill, so it runs once per slot.
const adopt = (state, slots = true) => {
  state.ac.abort();
  state.ac = new AbortController();
  state.adopting = true;
  try {
    for (const listener of state.listeners) call(state, listener);
  } finally {
    state.adopting = false;
  }
  if (slots) fill(state, slotsIn(main()));
};
// The name of the block that holds an element: its id:: from the block's #block-<uuid> anchor,
// and in the live view its first line and the page version that line belongs to. An element in
// an embed belongs to the block that shows the embed, and one in a plugin's view in a
// {{renderer}} slot to the block that holds the slot, even when the view has list items.
const block = (element) => {
  let item = (element?.closest?.('.lsg-renderer') ?? element)?.closest?.('li');
  for (let embed; item && (embed = item.closest('.embed-page,.embed-block'));) item = embed.closest('li');
  const uuid = item?.querySelector(':scope>span[id^="block-"]')?.id.slice(6) || null;
  const line = item?.dataset.lsgLine ? Number(item.dataset.lsgLine) : null;
  return uuid || line ? hold({ uuid, line, version: line && live ? live.version() : null }) : null;
};
const dispose = (state) => {
  state.listeners.clear();
  state.changes.clear();
  state.slots.clear();
  for (const region of state.regions) region.remove();
  state.regions.clear();
  for (const remove of state.commands) remove();
  state.commands.clear();
};
function hostFor(plugin, state) {
  const host = {
    apiVersion: 1,
    document: doc,
    baseURL: base.href,
    onPageAdopted(listener) {
      const entry = (a) => listener(a);
      state.listeners.add(entry);
      call(state, entry);
      return () => state.listeners.delete(entry);
    },
    onPageChanged(listener) {
      const entry = (a) => listener(a);
      state.changes.add(entry);
      return () => state.changes.delete(entry);
    },
    block,
    onMacroRendererSlotted(listener) {
      const entry = (a) => listener(a);
      state.slots.add(entry);
      if (!state.adopting) fill(state, slotsIn(main()), new Set([entry]));
      return () => state.slots.delete(entry);
    },
    persistentRegion(localId) {
      const element = doc.createElement('div');
      element.dataset.lsgPlugin = plugin.id;
      element.dataset.lsgRegion = String(localId);
      doc.body.append(element);
      state.regions.add(element);
      return hold({ element, dispose: () => { element.remove(); state.regions.delete(element); } });
    },
    // The live view's calls. Keep them in alphabetical order, one to a line.
    ...live && {
      currentBlock: live.currentBlock,
      currentPage: live.currentPage,
      edit: live.edit,
      getBlockProperty: live.getBlockProperty,
      getPage: live.getPage,
      getPageBlocksTree: live.getPageBlocksTree,
      getPagesFromNamespace: live.getPagesFromNamespace,
      getPagesTreeFromNamespace: live.getPagesTreeFromNamespace,
      insert: live.insert,
      registerBlockContextMenuItem(label, callback) {
        const remove = live.menuItem(state, label, callback);
        state.commands.add(remove);
        return remove;
      },
      registerCommandPalette(options, callback) {
        const remove = live.palette(state, options, callback);
        state.commands.add(remove);
        return remove;
      },
      registerCommandShortcut(keybinding, callback, opts) {
        const remove = live.shortcut(state, keybinding, callback, opts);
        state.commands.add(remove);
        return remove;
      },
      registerPageMenuItem(label, callback) {
        const remove = live.pageMenuItem(state, label, callback);
        state.commands.add(remove);
        return remove;
      },
      registerSlashCommand(label, callback) {
        const remove = live.command(state, label, callback);
        state.commands.add(remove);
        return remove;
      },
      remove: live.remove,
      removeBlockProperty: live.removeBlockProperty,
      selectedBlocks: live.selectedBlocks,
      text: live.text,
      upsertBlockProperty: live.upsertBlockProperty,
    },
  };
  live?.extend(host, plugin.id, state);
  return hold(host);
}
async function activate(plugin) {
  if (loaded.has(plugin.id)) return;
  loaded.add(plugin.id);
  for (const href of plugin.styles) doc.head.append(Object.assign(doc.createElement('link'), { rel: 'stylesheet', href: new URL(href, base).href }));
  let module;
  try {
    module = (await import(new URL(plugin.module, base).href)).default;
  } catch (error) {
    return warn(plugin.id, error);
  }
  if (module?.id !== plugin.id || module.apiVersion !== 1 || typeof module.setup !== 'function') {
    return warn(plugin.id, 'its default export must have this id, apiVersion 1 and setup(host); setup skipped');
  }
  if (live) await live.loadSettings(plugin.id);
  const state = { plugin, listeners: new Set(), changes: new Set(), slots: new Set(), regions: new Set(), commands: new Set(), cleanup: null, ac: new AbortController() };
  try {
    const cleanup = module.setup(hostFor(plugin, state));
    state.cleanup = typeof cleanup === 'function' ? cleanup : null;
    active.push(state);
  } catch (error) {
    dispose(state);
    warn(plugin.id, error);
  }
}
const activateAll = () => {
  for (const plugin of PLUGINS) {
    if (plugin.activation === 'after-load' || page.plugins?.[plugin.id]) activate(plugin);
  }
};
// Navigation: same-site page links and history traversal adopt the next page in place.
const local = (url) => url.origin === location.origin && url.pathname.startsWith(base.pathname) && /^([^/]+\.html)?$/.test(url.pathname.slice(base.pathname.length));
function notice(url) {
  doc.querySelector('[data-lsg-host-notice]')?.remove();
  const box = Object.assign(doc.createElement('div'), { role: 'status' });
  box.dataset.lsgHostNotice = '';
  box.style.cssText = 'position:fixed;bottom:16px;left:50%;transform:translateX(-50%);z-index:50;padding:8px 16px;border-radius:8px;background:var(--lsg-surface);color:var(--lsg-text);box-shadow:0 2px 8px rgba(0,0,0,.2)';
  const link = Object.assign(doc.createElement('a'), { href: url.href, textContent: 'Open the new version' });
  link.dataset.lsgFull = '';
  box.append('This site has been updated. ', link);
  doc.body.append(box);
}
// The header's Home button and the More menu's View as slides depend on the page.
function frame(next) {
  const swap = (selector) => {
    const mine = doc.querySelector(selector), theirs = next.querySelector(selector);
    if (mine && theirs) mine.replaceChildren(...theirs.childNodes);
  };
  swap('.lsg-left-sidebar');
  const toggle = (selector, place) => {
    const mine = doc.querySelector(selector), theirs = next.querySelector(selector);
    if (mine && !theirs) mine.remove();
    else if (theirs && !mine) place(theirs);
  };
  toggle('.lsg-header>a[href="index.html"]', (home) => doc.querySelector('.lsg-header-space')?.after(home));
  toggle('[data-lsg-slides]', (item) => doc.querySelector('#lsg-more-menu')?.prepend(item));
}
// Add the next page's styles and scripts that this document lacks, such as a query page's.
function head(next) {
  const have = new Set([...doc.head.children].map((node) => node.outerHTML));
  for (const node of next.head.children) {
    if (have.has(node.outerHTML) || node.matches('title,meta,[data-lsg-page],[data-lsg-host]')) continue;
    if (node.tagName !== 'SCRIPT') {
      doc.head.append(doc.importNode(node, true));
      continue;
    }
    const script = doc.createElement('script');
    for (const attribute of node.attributes) script.setAttribute(attribute.name, attribute.value);
    script.textContent = node.textContent;
    doc.head.append(script);
  }
}
function reveal(hash) {
  doc.activeElement?.blur?.();
  if (hash.startsWith('#zoom/')) return;
  const target = hash.length > 1 && window.logseqGardenerRevealFragment?.(hash);
  if (!target) return;
  if (!target.matches('a[href],button,input,select,textarea,summary,[tabindex]')) target.tabIndex = -1;
  target.focus({ preventScroll: true });
}
async function go(url, push) {
  const mine = ++serial;
  let next;
  try {
    const response = await fetch(url);
    if (!response.ok) throw new Error(response.status);
    next = new DOMParser().parseFromString(await response.text(), 'text/html');
  } catch {
    if (mine === serial) push ? location.assign(url) : location.reload();
    return;
  }
  if (mine !== serial) return;
  const meta = read(next), content = next.querySelector('main');
  if (!meta || !content) return push ? location.assign(url) : location.reload();
  if (meta.revision !== page.revision) {
    if (!push) history.pushState(history.state, '', page.url);
    return notice(url);
  }
  controller.abort();
  for (const state of active) state.ac.abort();
  if (push) {
    history.replaceState({ ...history.state, lsgY: scrollY }, '');
    history.pushState(null, '', url);
  }
  head(next);
  main().replaceWith(doc.adoptNode(content));
  doc.title = next.title;
  doc.querySelector('script[data-lsg-page]').textContent = next.querySelector('script[data-lsg-page]').textContent;
  frame(next);
  page = meta;
  path = location.pathname;
  controller = new AbortController();
  inits.forEach(run);
  activateAll();
  for (const state of active) adopt(state);
  scrollTo(0, push ? 0 : history.state?.lsgY || 0);
  reveal(url.hash);
  performance.mark('lsg-host-adopted', { detail: url.pathname });
}
async function start() {
  if (page.live) {
    try {
      live = (await import(new URL(page.live, location.href).href)).default({ active, adopt, block, current, call, main, fill: (elements) => { for (const state of active) fill(state, elements); }, redraw: () => { controller.abort(); controller = new AbortController(); inits.forEach(run); }, page: (meta) => { page = meta; doc.querySelector('script[data-lsg-page]').textContent = JSON.stringify(meta); activateAll(); } });
    } catch (error) {
      console.error(error);
    }
  }
  addEventListener('pagehide', (event) => {
    if (event.persisted) return;
    controller.abort();
    for (const state of active.splice(0)) {
      state.ac.abort();
      try {
        state.cleanup?.();
      } catch (error) {
        warn(state.plugin.id, error);
      }
      dispose(state);
    }
  });
  activateAll();
  if (page.live) return;
  history.scrollRestoration = 'manual';
  doc.addEventListener('click', (event) => {
    if (event.defaultPrevented || event.button || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    const link = event.target.closest?.('a[href]');
    if (!link || link.target && link.target !== '_self' || link.hasAttribute('download') || link.hasAttribute('data-lsg-full')) return;
    const url = new URL(link.href, location.href);
    if (!local(url) || url.pathname === location.pathname && url.search === location.search) return;
    event.preventDefault();
    go(url, true);
  });
  addEventListener('popstate', () => {
    if (location.pathname !== path) go(new URL(location.href), false);
  });
}
if (page) start();
