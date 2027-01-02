// The live web view's part of the plugin host. The host imports this module before it sets up
// plugins on a page whose metadata names it, and receives `edit`, `insert`, `remove`, `text`, `getPage`, `getPageBlocksTree`, `currentPage`, `currentBlock`, `selectedBlocks` and the property calls for the host
// object, `slotSignal` for the signals of `host.onMacroRendererSlotted` calls, `command` for `host.registerSlashCommand`, `palette` for `host.registerCommandPalette`, `menuItem` for `host.registerBlockContextMenuItem`, `pageMenuItem` for `host.registerPageMenuItem`, `loadSettings`, and `extend`, which adds `host.createPage`, `host.moveBlock`, `host.registerUIItem`, `host.provideModel`, `host.settings`, `host.useSettingsSchema`, `host.updateSettings`, `host.onSettingsChanged`, `host.showMsg`, `host.closeMsg` and `host.provideStyle`, and the page version that block names carry. live.js, the view's own script, applies each change
// from Neovim and calls `changed` with the blocks it replaced, removed and added; this module
// turns them into `onPageChanged` events. lsg/Ref/Plugin-Host-API, in
// logseq-gardener-docs/pages/lsg___Ref___Plugin-Host-API.md, documents the API.
const freeze = Object.freeze;

// A block's property lines, as Logseq 0.10.15's `simplified-property?` and `insert-property`
// read them: the lines of the form `key:: value` right after the block's first line when that
// line is a title, such as a paragraph or a heading, and from the first line otherwise, such as
// when it is itself a property or opens a code fence, a quote or a table.
const isProperty = (line) => /^\s?[^ ]+::/.test(line);
const isTitle = (line) => !isProperty(line) && !/^\s*(```|~~~|>|\|)/.test(line);
// Logseq's parser reads `due_date` and `Due-Date` as the key `due-date`.
const sameKey = (key) => key.toLowerCase().replaceAll('_', '-');
const keyOf = (line) => sameKey(line.trim().split('::')[0]);
const propertyLines = (lines) => {
  const start = isTitle(lines[0]) ? 1 : 0;
  let end = start;
  while (end < lines.length && isProperty(lines[end])) end++;
  return [start, end];
};
// A key a property line can hold, in lower case, or null.
export const propertyKey = (key) => (typeof key === 'string' && /^[^\s:]+$/.test(key) ? key.toLowerCase() : null);
// The value of the property `key` in a block's own text, trimmed, or null.
export const readProperty = (content, key) => {
  const lines = content.split('\n');
  const [start, end] = propertyLines(lines);
  for (let at = start; at < end; at++) {
    if (keyOf(lines[at]) === sameKey(key)) return lines[at].slice(lines[at].indexOf('::') + 2).trim();
  }
  return null;
};
// A block's own text with the property `key` set to `value`, or removed when `value` is null
// or undefined, as Logseq's upsertBlockProperty treats nil. An existing line takes the new
// value in place; a new one goes after the other properties and before `collapsed::`, which
// Logseq's file writer keeps last.
export const writeProperty = (content, key, value) => {
  const lines = content.split('\n');
  const [start, end] = propertyLines(lines);
  const at = lines.slice(start, end).findIndex((line) => keyOf(line) === sameKey(key));
  const line = value == null ? null : `${key}:: ${String(value).trim()}`;
  if (at >= 0) lines.splice(start + at, 1, ...(line === null ? [] : [line]));
  // An empty block has no first line to keep, so the property becomes it, as in Logseq.
  else if (line !== null && content === '') return line;
  else if (line !== null) lines.splice(end > start && keyOf(lines[end - 1]) === 'collapsed' ? end - 1 : end, 0, line);
  return lines.join('\n');
};

// Whether the browser runs on macOS, where Logseq's `mod` is Command.
const onMac = () => typeof navigator !== 'undefined' && /mac/i.test(navigator.userAgentData?.platform ?? navigator.platform ?? '');
// A key as Logseq writes it, such as `mod+shift+e`, in the one form live.js reads from key
// events: modifiers in the order mod, ctrl, meta, alt, shift, then the key in lower case, where
// `mod` is Command on macOS and Control elsewhere. A sequence such as `g n` keeps its space.
export const keyForm = (text, mac = onMac()) => {
  if (typeof text !== 'string' || !text.trim()) return null;
  return text.trim().toLowerCase().split(/\s+/).map((combo) => {
    // A last `+`, as in `mod++`, is the key itself.
    const parts = combo.split(/\+(?!$)/).filter(Boolean);
    const key = parts.pop();
    const has = new Set(parts.map((part) => ({ command: 'meta', cmd: 'meta', option: 'alt', opt: 'alt', control: 'ctrl' })[part] ?? part)
      .map((part) => (part === 'meta' && mac) || (part === 'ctrl' && !mac) ? 'mod' : part));
    return [...['mod', 'ctrl', 'meta', 'alt', 'shift'].filter((part) => has.has(part)), { arrowup: 'up', arrowdown: 'down', arrowleft: 'left', arrowright: 'right', esc: 'escape', return: 'enter' }[key] ?? key].join('+');
  }).join(' ');
};
// The keys that move the caret or delete text in the block editor with any modifier.
const EDITING_KEYS = new Set(['up', 'down', 'left', 'right', 'home', 'end', 'pageup', 'pagedown', 'backspace', 'delete']);
// Why a plugin can't have `key`, or null when it can. The editor types a key without Mod or
// Ctrl, Option and AltGr included, and the site reads `t` and `g` as the start of its own
// sequences; `own` holds the live view's and the browser's keys, and `taken` the keys
// earlier palette commands have.
export const keyRefusal = (key, own, taken) => {
  if (key.includes(' ')) return 'a key sequence';
  if (!/^(mod|ctrl)\+/.test(key)) return 'a key without Mod or Ctrl';
  if (EDITING_KEYS.has(key.split('+').pop())) return 'a key that moves the caret or deletes text';
  if (own.has(key)) return 'a key the live view or the browser uses';
  if (taken.has(key)) return 'a key an earlier command has';
  return null;
};

// A plugin's settings, as Logseq 0.10.15 keeps them. `mergeSettings` merges as Logseq's
// deepMerge does: a plain object merges key by key, and an array or any other value replaces
// what was there. It changes neither argument.
const plain = (value) => value !== null && typeof value === 'object' && !Array.isArray(value);
export const mergeSettings = (target, source) => {
  const merged = { ...target };
  for (const [key, value] of Object.entries(source)) {
    merged[key] = plain(value) && plain(merged[key]) ? mergeSettings(merged[key], value) : value;
  }
  return merged;
};
// The settings a plugin reads: each schema item's `default` under its `key` where the file
// lacks the key, as Logseq's mergeSettingsWithSchema does.
export const withDefaults = (schema, settings) => {
  const defaults = {};
  for (const item of Array.isArray(schema) ? schema : []) {
    if (plain(item) && typeof item.key === 'string' && 'default' in item) defaults[item.key] = item.default;
  }
  return Object.assign(defaults, settings);
};
// A settings file's text as an object, or null when it holds no JSON object. A missing file
// reads as {}, as Logseq creates it.
export const parseSettings = (text) => {
  if (text == null) return {};
  try {
    const value = JSON.parse(text);
    return plain(value) ? value : null;
  } catch {
    return null;
  }
};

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
  // A {{renderer}} slot's signal: its block's, which ends when the block changes again or goes,
  // or for a slot outside every block, one that ends when the whole <main> is replaced.
  let outside = new AbortController();
  const slotSignal = (slot) => {
    const item = slot.closest('li[data-lsg-line]');
    if (!item) return outside.signal;
    return signals.get(item)?.signal ?? signalFor(item);
  };
  // The `/` commands plugins added to the block editor's menu, in the order they were added.
  const commands = [];
  // The commands plugins added to the command palette, in the order they were added.
  const paletteCommands = [];
  // The items plugins added to the block menu, in the order they were added.
  const menuItems = [];
  // The items plugins added to the page items in More, in the order they were added.
  const pageMenuItems = [];
  addEventListener('pagehide', (event) => {
    if (event.persisted) return;
    for (const controller of signals.values()) controller.abort();
    signals.clear();
    outside.abort();
    commands.length = 0;
    paletteCommands.length = 0;
    menuItems.length = 0;
    pageMenuItems.length = 0;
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
    // The plugins' palette commands, for live.js's palette and keys. `run` takes the block
    // editor's saved block as `element`, or the selected blocks as `elements`.
    palette: () => paletteCommands.map(({ id, label, keys, mode, run }) => freeze({ id, label, keys, mode, run })),
    // The ids of the plugins with a settings schema, for the palette's Settings commands.
    settingsPlugins: () => [...records.values()].filter((record) => record.schema.length).map((record) => record.id),
    // A plugin's settings for live.js's settings form: its schema, the settings it reads now,
    // a save of one key, as Logseq's form sets one key, and a listener for later changes.
    settingsForm(id) {
      const record = records.get(id);
      if (!record) return null;
      return freeze({
        id,
        schema: deepCopy(record.schema),
        settings: () => record.view,
        save: (key, value) => updateSettings(id, { [key]: value }),
        listen: (listener) => onSettingsChanged(id, listener),
      });
    },
    // The labels of the plugins' block menu items, which live.js reads when the menu opens.
    menuItems: () => menuItems.map((item) => item.label),
    // Run the block menu item at `index`, if it still has `label`, with the name of the block
    // that holds `element`.
    runMenuItem(index, label, element) {
      const item = menuItems[index];
      if (item?.label !== label) return;
      const block = host.block(element);
      if (!block) return console.warn(`lsg plugin ${item.state.plugin.id}: no block to run "${label}" on`);
      host.call(item.state, item.run, freeze({ block }));
    },
    // The labels of the plugins' page menu items, which live.js reads when More opens.
    pageMenuItems: () => pageMenuItems.map((item) => item.label),
    // Run the page menu item at `index`, if it still has `label`, with `page`, the shown
    // page's name in lower case, as Logseq's page menu passes it.
    runPageMenuItem(index, label, page) {
      const item = pageMenuItems[index];
      if (item?.label !== label || typeof page !== 'string' || !page) return;
      host.call(item.state, item.run, freeze({ page }));
    },
    // The page metadata a change altered, which plugins read from their next adoption on.
    page: (meta) => host.page(meta),
    changed({ old, version, all, replaced, changes }) {
      // A whole redraw drops the buttons beside the title, which go back by the new title.
      if (uiItems.length) drawUIItems();
      if (all) {
        for (const controller of signals.values()) controller.abort();
        signals.clear();
        outside.abort();
        outside = new AbortController();
      }
      if (replaced) {
        host.redraw();
        // The slots are filled below, once, from the change.
        for (const state of host.active) if (adoptsOnly(state)) host.adopt(state, false);
      }
      const blocks = [];
      for (const { change, from, to } of changes) {
        if (from) end(from);
        let block = host.block(to ?? from);
        if (!block) continue;
        if (!to) block = freeze({ ...block, version: block.line ? old : null });
        blocks.push(freeze({ block, change, element: to, signal: to ? signalFor(to) : AbortSignal.abort() }));
      }
      // Fill the {{renderer}} slots of each changed or added block, or every slot when the
      // whole <main> was replaced, before change listeners run. A slot in a child block
      // belongs to the child, which the change names itself.
      const slots = all ? [...host.main()?.querySelectorAll('span.lsg-renderer') ?? []]
        : changes.filter(({ to }) => to).flatMap(({ to }) => [...to.querySelectorAll('span.lsg-renderer')].filter((slot) => slot.closest('li[data-lsg-line]') === to));
      if (slots.length) host.fill(slots);
      const event = freeze({ page: host.current(), main: host.main(), version, blocks: freeze(blocks) });
      for (const state of host.active) for (const listener of state.changes) host.call(state, listener, event);
    },
  };

  // A name's current line and version: a `uuid` follows the block to its line in the page
  // the browser shows. The live view's server follows a name without one from its own
  // version through the page's later changes, until a change touches the block.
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
  // replaces. The name that comes back has no `uuid` and names the version read, so an edit
  // with it after anyone changed the block settles as stale instead of overwriting their
  // typing.
  const text = async (block) => {
    const { line, version } = resolve(block);
    const missing = (reason) => freeze({ found: false, reason });
    if (!line || version == null) return missing('stale');
    const query = new URLSearchParams({ source: view.source, line: String(line), version: String(version), follow: '1' });
    const answer = await fetch('/_lsg/live/block?' + query, { cache: 'no-store', headers: { 'X-Lsg-Live-Token': view.token } })
      .then((response) => (response.ok || response.status === 409 ? response.json() : { result: 'refused' }))
      .catch(() => ({ result: 'refused' }));
    if (typeof answer.text !== 'string') return missing(answer.result === 'refused' ? 'refused' : 'stale');
    return freeze({ found: true, content: answer.text, block: freeze({ uuid: null, line: answer.line, version: answer.version }) });
  };

  const settle = (result) => freeze({ landed: false, reason: result === 'refused' || result === 'timeout' ? result : 'stale' });
  // Send an edit of the named block to the live view's server, which follows the name to the
  // page's latest version, asks Neovim and answers once Neovim's next change shows whether it
  // landed, or after its time limit. The server knows the latest version, which can be newer
  // than the one the browser shows, such as after a landed edit whose page update hasn't
  // arrived.
  const send = async (block, fields, follow = true) => {
    const { uuid, line, version } = resolve(block);
    if (!line || version == null) return { uuid, result: 'stale' };
    const answer = await fetch('/_lsg/live/edit', {
      method: 'POST',
      cache: 'no-store',
      headers: { 'X-Lsg-Live-Token': view.token, 'Content-Type': 'application/json' },
      body: JSON.stringify({ source: view.source, line, version, follow, ...fields }),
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
  // Remove a block with its children, as Logseq's removeBlock does. A name from an older
  // version settles as stale: following it would keep only the block's own lines from being
  // changed since, and the removal also takes children someone may have typed.
  const remove = async ({ block } = {}) => {
    const answer = await send(block, { content: '', action: 'remove' }, false);
    return answer.result === 'landed' ? freeze({ landed: true }) : settle(answer.result);
  };

  // Move a block with its children, as Logseq 0.10.15's moveBlock does: right before `target`
  // with `before`, first among its children with `children`, and otherwise just after it and
  // its children. The server sends the live view's `drop` edit, so the move is one edit and one
  // undo step, and it moves nothing when the target is the block or inside it. Both names
  // follow their blocks through later changes. A block the shown page doesn't hold, such as
  // one on another page, moves nothing and logs a warning under the plugin's id.
  const moveBlock = async (id, src, target, options) => {
    const from = resolve(nameOf(src));
    const to = resolve(nameOf(target));
    const { before, children } = options && typeof options === 'object' ? options : {};
    if ((from.uuid && !from.line) || (to.uuid && !to.line)) {
      console.warn(`lsg plugin ${id}: moveBlock moves only blocks on the page the live view shows`);
      return settle('refused');
    }
    if (!to.line || to.version == null) return settle('stale');
    const place = before ? 'top' : children ? 'nested' : 'sibling';
    const answer = await send(nameOf(src), { content: '', action: 'drop', target: to.line, target_version: to.version, to: place });
    if (answer.result !== 'landed') return settle(answer.result);
    return freeze({ landed: true, block: freeze({ uuid: answer.uuid, line: answer.line, version: answer.version }) });
  };

  // Read, set and remove one property of a block, as Logseq's getBlockProperty,
  // upsertBlockProperty and removeBlockProperty do. Each reads the block with `text`, and a
  // change writes the new text with `edit` under the name `text` returned, so it settles as
  // `edit` does and never overwrites a change made after the read.
  const nameOf = (block) => (typeof block === 'string' ? { uuid: block } : block);
  const getBlockProperty = async (block, key) => {
    const name = propertyKey(key);
    if (!name) return null;
    const read = await text(nameOf(block));
    return read.found ? readProperty(read.content, name) : null;
  };
  const changeProperty = async (block, key, value) => {
    const name = propertyKey(key);
    if (!name || (value != null && /[\r\n]/.test(String(value)))) return settle('refused');
    const read = await text(nameOf(block));
    if (!read.found) return settle(read.reason);
    const content = writeProperty(read.content, name, value);
    const uuid = nameOf(block)?.uuid ?? null;
    if (content === read.content) return freeze({ landed: true, block: freeze({ ...read.block, uuid }) });
    const result = await edit({ block: read.block, content });
    return result.landed ? freeze({ landed: true, block: freeze({ ...result.block, uuid }) }) : result;
  };
  const upsertBlockProperty = (block, key, value) => changeProperty(block, key, value);
  const removeBlockProperty = (block, key) => changeProperty(block, key, null);

  // Read another page of the garden, or its blocks as a tree, as Logseq's getPage and
  // getPageBlocksTree do. The server finds the page by its name in lower case, as Logseq does,
  // and reads each page's unsaved Neovim text. Each answer is frozen through, so a plugin can't
  // change what another plugin reads. A name that is not a string, a refusal or no answer
  // gives null.
  const deepFreeze = (value) => {
    if (value && typeof value === 'object') {
      for (const item of Object.values(value)) deepFreeze(item);
      freeze(value);
    }
    return value;
  };
  const askPage = async (name, blocks) => {
    if (typeof name !== 'string' || !name.trim()) return null;
    const query = `name=${encodeURIComponent(name)}&source=${encodeURIComponent(view.source)}${blocks ? '&blocks=1' : ''}`;
    const answer = await fetch('/_lsg/live/page?' + query, { cache: 'no-store', headers: { 'X-Lsg-Live-Token': view.token } })
      .then((response) => (response.ok ? response.json() : null))
      .catch(() => null);
    return deepFreeze((blocks ? answer?.blocks : answer?.page) ?? null);
  };
  const getPage = (name) => askPage(name, false);
  const getPageBlocksTree = (name) => askPage(name, true);

  // Make a page, as Logseq 0.10.15's createPage does: the server answers with the page the
  // name finds, or writes the new page's file when `properties` give it one, and with
  // `redirect` opens it in Neovim and names its route, which the browser then goes to. The
  // promise settles with the page, in getPage's shape, or null.
  const createPage = async (name, properties, options) => {
    if (typeof name !== 'string' || !name.trim()) return null;
    // Logseq adds no empty block after the properties it writes, so createFirstBlock changes
    // nothing a file holds, and journal changes nothing either.
    const { redirect, format } = options && typeof options === 'object' ? options : {};
    const body = {
      name,
      properties: properties && typeof properties === 'object' && !Array.isArray(properties) ? properties : {},
      ...typeof redirect === 'boolean' && { redirect },
      ...format != null && { format: String(format) },
    };
    const answer = await fetch('/_lsg/live/create-page', {
      method: 'POST',
      cache: 'no-store',
      headers: { 'X-Lsg-Live-Token': view.token, 'Content-Type': 'application/json' },
      body: JSON.stringify(body),
    }).then((response) => (response.ok ? response.json() : null)).catch(() => null);
    // The plugin reads the answer before the browser leaves for the new page.
    if (answer?.route && answer.route !== location.pathname) setTimeout(() => view.go?.(answer.route), 0);
    return deepFreeze(answer?.page ?? null);
  };

  // The page shown, the block being edited and the selected blocks, as Logseq's
  // getCurrentPage, getCurrentBlock and getSelectedBlocks answer. live.js tells which blocks
  // these are; each comes back as the name host.block gives. A zoomed view's current page is
  // the zoomed block, as Logseq routes a zoom to the block's uuid.
  const focus = () => view.focus?.() ?? { editing: null, zoomed: null, selected: [] };
  const currentPage = async () => {
    const { zoomed } = focus();
    if (zoomed) return host.block(zoomed);
    const id = host.current?.()?.id;
    return id ? getPage(id) : null;
  };
  const currentBlock = async () => {
    const { editing, selected } = focus();
    const item = editing ?? selected[0];
    return item ? host.block(item) : null;
  };
  const selectedBlocks = async () => {
    const blocks = focus().selected.map((item) => host.block(item)).filter(Boolean);
    return blocks.length ? freeze(blocks) : null;
  };

  // Each plugin's settings file, by plugin id: its text's object, the tag the server gave
  // the text, the schema and the listeners. A plugin the server refused has no tag, keeps {}
  // and isn't watched.
  const records = new Map();
  const deepCopy = (value) => deepFreeze(structuredClone(value));
  const viewOf = (record) => deepCopy(withDefaults(record.schema, record.value ?? {}));
  const askSettings = (query, signal) => fetch('/_lsg/live/settings?' + query, { cache: 'no-store', signal, headers: { 'X-Lsg-Live-Token': view.token } })
    .then((response) => (response.ok ? response.json() : null));
  // Take a file's new text and tag, and call the listeners when the settings a plugin reads
  // changed.
  const apply = (record, text, tag) => {
    if (record.tag === tag) return;
    const before = record.view;
    Object.assign(record, { tag, value: parseSettings(text) });
    record.view = viewOf(record);
    if (JSON.stringify(before) === JSON.stringify(record.view)) return;
    for (const listener of [...record.listeners]) {
      try {
        listener(record.view, before);
      } catch (error) {
        console.warn(`lsg plugin ${record.id}:`, error);
      }
    }
  };
  // One waiting request for the plugins that listen for changes: the server answers when a
  // file's tag differs from the one sent, or after a while with none changed. A plugin that
  // doesn't listen holds no connection open.
  let watching = null;
  const watch = () => {
    watching?.abort();
    const controller = watching = new AbortController();
    const loop = async () => {
      while (!controller.signal.aborted) {
        const watched = [...records.values()].filter((record) => record.tag && record.listeners.size);
        if (!watched.length) return;
        const query = `ids=${watched.map((record) => record.id).join(',')}&tags=${watched.map((record) => encodeURIComponent(record.tag)).join(',')}`;
        const answer = await askSettings(query, controller.signal).catch(() => null);
        if (controller.signal.aborted) return;
        // A refused or failed request waits a moment, so a stopped server isn't asked in a loop.
        if (!answer) await new Promise((done) => setTimeout(done, 2000));
        for (const [id, file] of Object.entries(answer?.settings ?? {})) {
          const record = records.get(id);
          if (record) apply(record, file.text, file.tag);
        }
      }
    };
    loop();
  };
  addEventListener('pagehide', (event) => {
    if (!event.persisted) watching?.abort();
  });
  // Read a plugin's settings file before its setup runs, then watch it.
  const read = async (record) => {
    const answer = await askSettings(`ids=${encodeURIComponent(record.id)}`).catch(() => null);
    const file = answer?.settings?.[record.id];
    if (file) apply(record, file.text, file.tag);
    return Boolean(file);
  };
  const loadSettings = async (id) => {
    const record = { id, tag: null, value: {}, schema: [], listeners: new Set(), view: null };
    record.view = viewOf(record);
    records.set(id, record);
    await read(record);
  };
  const settings = (id) => records.get(id)?.view ?? freeze({});
  // Logseq writes the defaults the file lacks into the file, so a person sees every setting
  // there; the write settles in the background.
  const useSettingsSchema = (id, schema) => {
    const record = records.get(id);
    if (!record) return;
    record.schema = Array.isArray(schema) ? structuredClone(schema) : [];
    record.view = viewOf(record);
    const missing = Object.fromEntries(Object.entries(withDefaults(record.schema, {})).filter(([key]) => !(key in (record.value ?? {}))));
    if (record.tag && record.value && Object.keys(missing).length) updateSettings(id, missing);
  };
  // Merge `attrs` into the file's settings and write them as Logseq does. When another
  // change reached the file first, merge into that change and try again.
  const updateSettings = async (id, attrs) => {
    const record = records.get(id);
    if (!plain(attrs) || !record) return freeze({ saved: false, reason: 'refused' });
    // A first read that failed is tried again before the write.
    if (!record.tag && !(await read(record))) return freeze({ saved: false, reason: 'refused' });
    for (let tries = 0; tries < 3; tries++) {
      if (!record.value) return freeze({ saved: false, reason: 'unreadable' });
      const text = JSON.stringify(mergeSettings(record.value, attrs), null, 2);
      const sent = record.tag;
      const answer = await fetch('/_lsg/live/settings', {
        method: 'POST',
        cache: 'no-store',
        headers: { 'X-Lsg-Live-Token': view.token, 'Content-Type': 'application/json' },
        body: JSON.stringify({ id, tag: sent, text }),
      }).then((response) => (response.ok ? response.json() : null)).catch(() => null);
      if (answer?.result === 'saved') {
        // A newer change the waiting request already brought stays.
        if (record.tag === sent) apply(record, text, answer.tag);
        return freeze({ saved: true });
      }
      if (answer?.result !== 'changed') return freeze({ saved: false, reason: answer?.result === 'unreadable' ? 'unreadable' : 'refused' });
      apply(record, answer.text, answer.tag);
    }
    return freeze({ saved: false, reason: 'refused' });
  };
  const onSettingsChanged = (id, listener) => {
    const record = records.get(id);
    if (!record || typeof listener !== 'function') return () => {};
    const entry = (...values) => listener(...values);
    record.listeners.add(entry);
    if (record.tag && record.listeners.size === 1) watch();
    return () => record.listeners.delete(entry);
  };

  // Show and close a notice in the live view's stack, as Logseq's logseq.UI.showMsg and
  // closeMsg do. live.js draws the notices; showMsg answers with a promise of the key, as
  // Logseq's call across its plugin frame does.
  const showMsg = (content, status, options) => Promise.resolve(view.showMsg?.(content, status, options && typeof options === 'object' ? options : {}) ?? null);
  const closeMsg = (key) => void view.closeMsg?.(key);

  // Add a plugin's CSS to the page, as Logseq 0.10.15's provideStyle does: `style` is a CSS
  // string or `{ key, style }`, and a later call with the same key from the same plugin replaces
  // that style's text. Each style goes just before the garden's custom.css, after the styles
  // already provided, so the person's custom.css wins a tie, as when Logseq starts: it appends
  // custom.css after plugins load. The host removes the styles when it removes the plugin.
  const provideStyle = (state, style) => {
    const key = typeof style === 'object' && style?.key ? String(style.key) : null;
    const css = typeof style === 'object' && style ? style.style : style;
    if (typeof css !== 'string' || !css.trim()) return;
    if (!state.styles) {
      const styles = state.styles = new Map();
      state.commands.add(() => {
        for (const element of styles.values()) element.remove();
        styles.clear();
      });
    }
    const have = key && state.styles.get(key);
    if (have) {
      have.textContent = css;
      return;
    }
    const element = document.createElement('style');
    element.dataset.lsgPluginStyle = state.plugin.id;
    if (key) element.dataset.lsgStyleKey = key;
    element.textContent = css;
    const customPath = new URL('custom.css', document.baseURI).pathname;
    const custom = [...document.head.querySelectorAll('link[rel="stylesheet"]')].find((link) => link.href && new URL(link.href).pathname === customPath);
    if (custom) custom.before(element);
    else document.head.append(element);
    state.styles.set(key ?? Symbol('style'), element);
  };

  // A plugin's buttons, as Logseq 0.10.15's registerUIItem draws them: `toolbar` items in the
  // header just before More, `pagebar` items beside the page title, each type ordered by key.
  // Each item has Logseq's wrappers, an outer div with the id `injected-ui-item-<key>-<plugin>`
  // and an inner div with the id `<plugin>--<key>` that holds the template, so a plugin's CSS for
  // Logseq finds them. An element's `data-on-<type>` names the function of the plugin's model,
  // from provideModel, that the event calls.
  // https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/plugins.cljs#L1006-L1025
  // https://github.com/logseq/logseq/blob/0.10.15/libs/src/helpers.ts#L296-L470
  const uiItems = [];
  const UI_EVENTS = ['click', 'focus', 'focusin', 'focusout', 'blur', 'dblclick', 'keyup', 'keypress', 'keydown', 'change', 'input', 'contextmenu'];
  addEventListener('pagehide', (event) => {
    if (!event.persisted) uiItems.length = 0;
  });
  // The container of a type's items, made and put in its place when missing: before More, or
  // just before the title, outside it, so a right-click on a button opens no page menu. live.css
  // floats it right, so it shows at the title's right.
  const uiContainer = (type) => {
    const title = type === 'pagebar' ? document.querySelector('main > h1') : null;
    const anchor = type === 'toolbar' ? document.querySelector('.lsg-header > .lsg-more') : title;
    if (!anchor) return null;
    let box = document.querySelector(`.lsg-live-ui-items[data-type="${type}"]`);
    if (!box) {
      box = Object.assign(document.createElement('div'), { className: 'lsg-live-ui-items ui-items-container' });
      box.dataset.type = type;
    }
    if (type === 'toolbar' && box.nextElementSibling !== anchor) anchor.before(box);
    if (type === 'pagebar' && title.previousElementSibling !== box) title.before(box);
    return box;
  };
  // Draw every item in key order; an item drawn before keeps its element and its listeners.
  const drawUIItems = () => {
    for (const type of ['toolbar', 'pagebar']) {
      // Items with one key, from different plugins, follow their plugin ids, so plugins that
      // load in a different order draw the same header.
      const order = (a, b) => (a < b ? -1 : a > b ? 1 : 0);
      const items = uiItems.filter((item) => item.type === type).sort((a, b) => order(a.key, b.key) || order(a.state.plugin.id, b.state.plugin.id));
      const box = uiContainer(type);
      const wanted = items.map((item) => item.outer);
      // Drawing the same items again would take the focus from a button the person is on.
      if (!box) document.querySelector(`.lsg-live-ui-items[data-type="${type}"]`)?.remove();
      else if (box.children.length !== wanted.length || wanted.some((element, at) => box.children[at] !== element)) box.replaceChildren(...wanted);
    }
  };
  // Logseq cleans a template with DOMPurify. A plugin already runs in the page, so this keeps
  // out only what page text a plugin didn't escape could carry: scripts, `on…` attributes and
  // `javascript:` links.
  const cleanTemplate = (html) => {
    const template = document.createElement('template');
    template.innerHTML = html;
    for (const script of template.content.querySelectorAll('script')) script.remove();
    for (const element of template.content.querySelectorAll('*')) {
      for (const { name, value } of [...element.attributes]) {
        if (/^on/i.test(name) || (/^(href|src|action|formaction|xlink:href)$/i.test(name) && /^\s*javascript:/i.test(value))) element.removeAttribute(name);
      }
    }
    return template.content;
  };
  // Logseq's `transformableEvent`: what a model function hears of the element and the event.
  const uiEvent = (trigger, event) => {
    const value = { type: event.type };
    for (const key of ['value', 'id', 'className']) value[key] = trigger[key];
    value.dataset = { ...trigger.dataset };
    if ('rect' in trigger.dataset) value.rect = trigger.getBoundingClientRect().toJSON();
    return value;
  };
  const registerUIItem = (state, type, options) => {
    const id = state.plugin.id;
    const { key, template } = options && typeof options === 'object' ? options : {};
    if (!['toolbar', 'pagebar'].includes(type) || typeof key !== 'string' || !key || typeof template !== 'string') return () => {};
    const have = uiItems.find((item) => item.state === state && item.key === key);
    if (!template) {
      if (have) uiItems.splice(uiItems.indexOf(have), 1);
      drawUIItems();
      return () => {};
    }
    let item = have;
    if (!item) {
      const outer = document.createElement('div');
      outer.id = `injected-ui-item-${key}-${id}`;
      outer.title = key;
      outer.dataset.lsgUiItem = key;
      outer.dataset.lsgPlugin = id;
      const inner = document.createElement('div');
      inner.id = `${id}--${key}`;
      inner.dataset.injectedUi = inner.id;
      outer.append(inner);
      for (const kind of UI_EVENTS) {
        const attribute = `on${kind[0].toUpperCase()}${kind.slice(1)}`;
        inner.addEventListener(kind, (event) => {
          const trigger = event.target instanceof Element ? event.target.closest(`[data-on-${kind}]`) : null;
          if (!trigger || !inner.contains(trigger)) return;
          if (trigger.dataset.preventDefault?.toLowerCase() === 'true') event.preventDefault();
          const name = trigger.dataset[attribute];
          const run = state.model?.[name];
          if (typeof run !== 'function') return console.warn(`lsg plugin ${id}: its model has no function "${name}" for ${kind}`);
          host.call(state, (value) => Promise.resolve(run(value)).catch((error) => console.warn(`lsg plugin ${id}:`, error)), uiEvent(trigger, event));
        });
      }
      item = { state, key, outer, inner };
      uiItems.push(item);
      if (!state.uiItems) {
        state.uiItems = true;
        state.commands.add(() => {
          for (let at = uiItems.length - 1; at >= 0; at--) if (uiItems[at].state === state) uiItems.splice(at, 1);
          drawUIItems();
        });
      }
    }
    item.type = type;
    item.outer.className = `injected-ui-item-${type}`;
    item.inner.replaceChildren(cleanTemplate(template));
    drawUIItems();
    return () => {
      const at = uiItems.indexOf(item);
      if (at < 0) return;
      uiItems.splice(at, 1);
      drawUIItems();
    };
  };
  // Logseq's provideModel merges `model` into the plugin's model.
  const provideModel = (state, model) => {
    if (model && typeof model === 'object') Object.assign(state.model ??= {}, model);
  };

  // Give a plugin's host object createPage, moveBlock, the settings calls, showSettingsUI and hideSettingsUI, the message calls, provideStyle, registerUIItem and provideModel, before the
  // host freezes it. `useSettingsSchema`, `provideStyle` and `provideModel` return the host, as Logseq's return
  // `this`.
  const extend = (target, id, state) => Object.defineProperties(target, {
    createPage: { enumerable: true, value: createPage },
    moveBlock: { enumerable: true, value: (src, target, options) => moveBlock(id, src, target, options) },
    provideStyle: { enumerable: true, value: (style) => (provideStyle(state, style), target) },
    // Open and close the plugin's settings form, as Logseq's showSettingsUI and hideSettingsUI
    // open and close its settings panel. live.js draws the form.
    showSettingsUI: { enumerable: true, value: () => void view.showSettings?.(id) },
    hideSettingsUI: { enumerable: true, value: () => void view.hideSettings?.(id) },
    registerUIItem: { enumerable: true, value: (type, options) => registerUIItem(state, type, options) },
    provideModel: { enumerable: true, value: (model) => (provideModel(state, model), target) },
    showMsg: { enumerable: true, value: showMsg },
    closeMsg: { enumerable: true, value: closeMsg },
    settings: { enumerable: true, get: () => settings(id) },
    useSettingsSchema: { enumerable: true, value: (schema) => (useSettingsSchema(id, schema), target) },
    updateSettings: { enumerable: true, value: (attrs) => updateSettings(id, attrs) },
    onSettingsChanged: { enumerable: true, value: (listener) => {
      const remove = onSettingsChanged(id, listener);
      state.commands.add(remove);
      return remove;
    } },
  });

  // Add `callback` under `label` to `list`, and return a function that removes it. A label that
  // is empty or not a string, or a callback that is not a function, adds nothing.
  const register = (list, state, label, callback) => {
    if (typeof label !== 'string' || !label || typeof callback !== 'function') return () => {};
    // A rejected promise from an async callback is logged as a thrown error is.
    const run = (value) => Promise.resolve(callback(value)).catch((error) => console.warn(`lsg plugin ${state.plugin.id}:`, error));
    const entry = { label, run, state };
    list.push(entry);
    return () => {
      const at = list.indexOf(entry);
      if (at >= 0) list.splice(at, 1);
    };
  };
  // Add a command to the block editor's `/` menu, as Logseq's registerSlashCommand does with a
  // callback. Logseq's other form, a list of editor steps, registers nothing.
  const command = (state, label, callback) => register(commands, state, label, callback);
  // Add an item to the block menu, as Logseq's registerBlockContextMenuItem does.
  const menuItem = (state, label, callback) => register(menuItems, state, label, callback);
  // Add an item to the page items in More, as Logseq's registerPageMenuItem does.
  const pageMenuItem = (state, label, callback) => register(pageMenuItems, state, label, callback);

  // Add a command to the command palette, as Logseq's registerCommandPalette does, with its
  // `keybinding` as its keys, less any key `keyRefusal` refuses.
  const palette = (state, { key, label, keybinding } = {}, callback) => {
    const id = state.plugin.id;
    if (typeof key !== 'string' || !key || typeof label !== 'string' || !label || typeof callback !== 'function') return () => {};
    const warn = (...message) => console.warn(`lsg plugin ${id}:`, ...message);
    const mac = onMac();
    const asked = (mac && keybinding?.mac) || keybinding?.binding;
    const own = new Set(view.ownKeys ?? []);
    const taken = new Set(paletteCommands.flatMap((command) => command.keys));
    const keys = [];
    for (const text of [asked].flat().filter((text) => typeof text === 'string' && text.trim())) {
      const form = keyForm(text, mac);
      const refusal = keyRefusal(form, own, taken);
      if (refusal) warn(`"${label}" can't have ${refusal}, ${text}; registered without it`);
      else if (!keys.includes(form)) keys.push(form);
    }
    const mode = ['editing', 'non-editing'].includes(keybinding?.mode) ? keybinding.mode : 'global';
    const entry = { id: `plugin.${id}/${key}`, label, keys, mode };
    if (paletteCommands.some((command) => command.id === entry.id)) {
      warn(`a palette command with the key "${key}" exists; "${label}" not registered`);
      return () => {};
    }
    entry.run = ({ element = null, elements = [] } = {}) => {
      if (!paletteCommands.includes(entry)) return;
      const block = element ? host.block(element) : null;
      if (element && !block) return warn(`no block to run "${label}" on`);
      const blocks = freeze(elements.map((item) => host.block(item)).filter(Boolean));
      host.call(state, (value) => Promise.resolve(callback(value)).catch((error) => warn(error)), freeze({ key, label, block, blocks }));
    };
    paletteCommands.push(entry);
    return () => {
      const at = paletteCommands.indexOf(entry);
      if (at >= 0) paletteCommands.splice(at, 1);
    };
  };

  return { edit, insert, remove, text, getPage, getPageBlocksTree, currentPage, currentBlock, selectedBlocks, getBlockProperty, upsertBlockProperty, removeBlockProperty, command, palette, menuItem, pageMenuItem, slotSignal, loadSettings, settings, useSettingsSchema, updateSettings, onSettingsChanged, showMsg, closeMsg, extend, version: () => view.version };
};
