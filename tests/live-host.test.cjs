// The live host module's property calls, the text they write and the results they settle with,
// and the plugins' palette commands with the keys they may take.
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const test = require('node:test');
const assert = require('node:assert/strict');

const url = pathToFileURL(path.join(__dirname, '../crates/logseq-gardener-lsp/src/features/live/host.mjs')).href;
const load = () => import(url);

const UUID = '6512a0f4-0000-4000-8000-000000000003';

test('a new property goes after the other properties, id:: included', async () => {
  const { writeProperty } = await load();
  assert.equal(writeProperty(`Water the plants\nid:: ${UUID}`, 'status', 'done'), `Water the plants\nid:: ${UUID}\nstatus:: done`);
});

test('a block without properties gets the property on its second line', async () => {
  const { writeProperty } = await load();
  assert.equal(writeProperty('Water the plants\nevery Monday', 'status', 'done'), 'Water the plants\nstatus:: done\nevery Monday');
  assert.equal(writeProperty('Water the plants', 'status', 'done'), 'Water the plants\nstatus:: done');
  assert.equal(writeProperty('', 'status', 'done'), 'status:: done');
});

test('a new property goes before collapsed::', async () => {
  const { writeProperty } = await load();
  assert.equal(writeProperty('Plants\nowner:: Ann\ncollapsed:: true', 'status', 'done'), 'Plants\nowner:: Ann\nstatus:: done\ncollapsed:: true');
  assert.equal(writeProperty('Plants\ncollapsed:: true', 'status', 'done'), 'Plants\nstatus:: done\ncollapsed:: true');
});

test('an existing property changes in place, whatever its letter case', async () => {
  const { writeProperty } = await load();
  assert.equal(writeProperty('Plants\nStatus:: todo\nowner:: Ann', 'status', ' done '), 'Plants\nstatus:: done\nowner:: Ann');
});

test('a block whose first line is a property', async () => {
  const { writeProperty, readProperty } = await load();
  assert.equal(writeProperty('owner:: Ann', 'status', 'done'), 'owner:: Ann\nstatus:: done');
  assert.equal(readProperty('owner:: Ann', 'owner'), 'Ann');
});

test('a block that opens a code fence, a quote or a table gets the property first', async () => {
  const { writeProperty, readProperty } = await load();
  assert.equal(writeProperty('```js\nlet x = 1\n```', 'status', 'done'), 'status:: done\n```js\nlet x = 1\n```');
  assert.equal(writeProperty('> a quote', 'status', 'done'), 'status:: done\n> a quote');
  assert.equal(writeProperty('status:: todo\n```js\nkey:: code\n```', 'status', 'done'), 'status:: done\n```js\nkey:: code\n```');
  assert.equal(readProperty('```\nkey:: code\n```', 'key'), null);
});

test('keys that differ only by _ and - are the same key, as Logseq parses them', async () => {
  const { writeProperty, readProperty } = await load();
  assert.equal(readProperty('Plants\ndue_date:: mon', 'due-date'), 'mon');
  assert.equal(writeProperty('Plants\ndue_date:: mon', 'due-date', 'tue'), 'Plants\ndue-date:: tue');
});

test('a property is read from the property lines only', async () => {
  const { readProperty } = await load();
  const content = 'Plants\nstatus:: done\n\nnotes\nowner:: Bob';
  assert.equal(readProperty(content, 'status'), 'done');
  assert.equal(readProperty(content, 'owner'), null);
});

test('removing a property drops its line; a missing one changes nothing', async () => {
  const { writeProperty } = await load();
  assert.equal(writeProperty('Plants\nstatus:: done\nowner:: Ann', 'status', null), 'Plants\nowner:: Ann');
  assert.equal(writeProperty('Plants\nowner:: Ann', 'status', undefined), 'Plants\nowner:: Ann');
});

test('a key must fit on a property line', async () => {
  const { propertyKey } = await load();
  assert.equal(propertyKey('Status'), 'status');
  for (const key of ['', 'two words', 'a::b', 3, null]) assert.equal(propertyKey(key), null);
});

// A live page with one block, whose text `fetch` answers, and the edits the host sends.
async function live(content, answers = [], base = { active: [] }) {
  const sent = [];
  globalThis.window = { logseqGardenerLive: { version: 4, source: 'pages/plants.md', token: 't' } };
  globalThis.addEventListener = () => {};
  globalThis.document = { querySelector: () => ({ parentElement: { dataset: { lsgLine: '3' } } }) };
  globalThis.CSS = { escape: (s) => s };
  globalThis.fetch = async (request, options) => {
    if (String(request).startsWith('/_lsg/live/block')) {
      const answer = answers.shift() ?? { text: content, line: 3, version: 4 };
      return { ok: true, json: async () => answer };
    }
    sent.push(JSON.parse(options.body));
    return { json: async () => ({ result: 'landed', line: 3, version: 5 }) };
  };
  const { default: setup } = await load();
  return { host: setup(base), sent };
}

test('upsertBlockProperty writes the block with edit and names it', async () => {
  const { host, sent } = await live(`Water the plants\nid:: ${UUID}`);
  const result = await host.upsertBlockProperty(UUID, 'status', 'done');
  assert.deepEqual(sent, [{ source: 'pages/plants.md', line: 3, version: 4, follow: true, content: `Water the plants\nid:: ${UUID}\nstatus:: done` }]);
  assert.deepEqual(result, { landed: true, block: { uuid: UUID, line: 3, version: 5 } });
});

test('getBlockProperty reads the value, or null', async () => {
  const { host } = await live('Plants\nstatus:: done');
  const block = { uuid: null, line: 3, version: 4 };
  assert.equal(await host.getBlockProperty(block, 'status'), 'done');
  assert.equal(await host.getBlockProperty(block, 'owner'), null);
});

test('a stale read sends nothing', async () => {
  const { host, sent } = await live('Plants', [{ result: 'stale' }]);
  assert.deepEqual(await host.upsertBlockProperty({ uuid: null, line: 3, version: 4 }, 'status', 'done'), { landed: false, reason: 'stale' });
  assert.deepEqual(sent, []);
});

test('a value with a line break is refused without a request', async () => {
  const { host, sent } = await live('Plants');
  assert.deepEqual(await host.upsertBlockProperty({ uuid: null, line: 3, version: 4 }, 'status', 'a\nb'), { landed: false, reason: 'refused' });
  assert.deepEqual(sent, []);
});

test('removing a property the block lacks sends nothing and lands', async () => {
  const { host, sent } = await live('Plants\nowner:: Ann');
  const result = await host.removeBlockProperty({ uuid: null, line: 3, version: 4 }, 'status');
  assert.deepEqual(result, { landed: true, block: { uuid: null, line: 3, version: 4 } });
  assert.deepEqual(sent, []);
});

// setBlockCollapsed through a plugin's host object, with the fold requests it posts.
async function folding(content, answers) {
  const { host, sent } = await live(content, answers);
  const target = {};
  host.extend(target, 'fold-test', { commands: new Set() });
  return { fold: target.setBlockCollapsed, sent };
}

test('setBlockCollapsed posts the fold request under the name text returned', async () => {
  const { fold, sent } = await folding('Plants');
  assert.deepEqual(await fold(UUID, true), { landed: true, block: { uuid: UUID, line: 3, version: 5 } });
  assert.deepEqual(await fold({ uuid: null, line: 3, version: 4 }, { flag: false }), { landed: true, block: { uuid: null, line: 3, version: 5 } });
  assert.deepEqual(sent, [
    { source: 'pages/plants.md', line: 3, version: 4, collapsed: true },
    { source: 'pages/plants.md', line: 3, version: 4, collapsed: false },
  ]);
});

test("setBlockCollapsed reads Logseq's forms of flag", async () => {
  const { fold, sent } = await folding('Plants\ncollapsed:: true', [{ text: 'Plants\ncollapsed:: true', line: 3, version: 4 }, { text: 'Plants', line: 3, version: 4 }]);
  await fold(UUID, 'toggle');
  await fold(UUID, { flag: 'toggle' });
  await fold(UUID, 'yes');
  await fold(UUID);
  assert.deepEqual(sent.map(({ collapsed }) => collapsed), [false, true, true, false]);
});

test('setBlockCollapsed sends nothing after a stale read', async () => {
  const { fold, sent } = await folding('Plants', [{ result: 'stale' }]);
  assert.deepEqual(await fold({ uuid: null, line: 3, version: 4 }, true), { landed: false, reason: 'stale' });
  assert.deepEqual(sent, []);
});

// The editing calls through a plugin's host object, with live.js's editor stubbed.
async function editing(editor) {
  const { host } = await live('');
  if (editor !== undefined) globalThis.window.logseqGardenerLive.editor = editor;
  const target = {};
  host.extend(target, 'editing-test', { commands: new Set() });
  return target;
}

test('insertAtEditingCursor hands the text to the open editor and settles with whether it took it', async () => {
  const typed = [];
  const target = await editing({ insert: (text) => { typed.push(text); return typeof text === 'string'; }, caret: () => null, text: () => null });
  assert.equal(await target.insertAtEditingCursor('at 10:30'), true);
  assert.equal(await target.insertAtEditingCursor(5), false);
  assert.deepEqual(typed, ['at 10:30', 5]);
});

test('getEditingCursorPosition and getEditingBlockContent read the open editor', async () => {
  const rect = { left: 10, top: 20, right: 310, bottom: 44, width: 300, height: 24, x: 10, y: 20 };
  const target = await editing({ insert: () => true, caret: () => ({ pos: 4, left: 32, top: 0, rect }), text: () => 'Call Ann' });
  const caret = await target.getEditingCursorPosition();
  assert.deepEqual(caret, { pos: 4, left: 32, top: 0, rect });
  assert.ok(Object.isFrozen(caret) && Object.isFrozen(caret.rect));
  assert.equal(await target.getEditingBlockContent(), 'Call Ann');
});

test('with no editor open the editing calls change nothing and settle with false, null and null', async () => {
  const closed = await editing({ insert: () => false, caret: () => null, text: () => null });
  assert.equal(await closed.insertAtEditingCursor('x'), false);
  assert.equal(await closed.getEditingCursorPosition(), null);
  assert.equal(await closed.getEditingBlockContent(), null);
  const bare = await editing(undefined);
  assert.equal(await bare.insertAtEditingCursor('x'), false);
  assert.equal(await bare.getEditingCursorPosition(), null);
  assert.equal(await bare.getEditingBlockContent(), null);
});

// The block menu items a plugin adds, and how live.js runs them.
const hostOf = (calls, named = { uuid: null, line: 3, version: 4 }) => ({
  active: [],
  block: (element) => (element ? named : null),
  call: (state, run, value) => { calls.push(value); return run(value); },
});

test('a block menu item is listed in order and runs with the block name', async () => {
  const calls = [];
  const { host: plugins } = await live('', [], hostOf(calls));
  const view = globalThis.window.logseqGardenerLiveHost;
  const state = { plugin: { id: 'reviewer' } };
  const ran = [];
  plugins.menuItem(state, 'Mark reviewed', ({ block }) => ran.push(['reviewed', block]));
  plugins.menuItem(state, 'Archive', ({ block }) => ran.push(['archive', block]));
  assert.deepEqual(view.menuItems(), ['Mark reviewed', 'Archive']);
  view.runMenuItem(1, 'Archive', {});
  await Promise.resolve();
  assert.deepEqual(ran, [['archive', { uuid: null, line: 3, version: 4 }]]);
  assert.deepEqual(calls, [{ block: { uuid: null, line: 3, version: 4 } }]);
});

test('a block menu item without a label or a callback adds nothing', async () => {
  const { host: plugins } = await live('', [], hostOf([]));
  const view = globalThis.window.logseqGardenerLiveHost;
  const state = { plugin: { id: 'reviewer' } };
  for (const [label, callback] of [['', () => {}], [3, () => {}], ['Steps', [['editor/insert', 'x']]], ['Nothing']]) {
    const remove = plugins.menuItem(state, label, callback);
    assert.equal(typeof remove, 'function');
    remove();
  }
  assert.deepEqual(view.menuItems(), []);
});

test('a removed block menu item, or a changed label at its index, runs nothing', async () => {
  const calls = [];
  const { host: plugins } = await live('', [], hostOf(calls));
  const view = globalThis.window.logseqGardenerLiveHost;
  const state = { plugin: { id: 'reviewer' } };
  const ran = [];
  const removeFirst = plugins.menuItem(state, 'Mark reviewed', () => ran.push('reviewed'));
  plugins.menuItem(state, 'Archive', () => ran.push('archive'));
  removeFirst();
  assert.deepEqual(view.menuItems(), ['Archive']);
  view.runMenuItem(0, 'Mark reviewed', {});
  view.runMenuItem(1, 'Archive', {});
  await Promise.resolve();
  assert.deepEqual(ran, []);
  // A block the host can't name runs nothing either.
  view.runMenuItem(0, 'Archive', null);
  assert.deepEqual(calls, []);
});

test('a block menu item that rejects is logged under the plugin id', async () => {
  const { host: plugins } = await live('', [], hostOf([]));
  const view = globalThis.window.logseqGardenerLiveHost;
  const warnings = [];
  const warn = console.warn;
  console.warn = (...args) => warnings.push(args.join(' '));
  try {
    plugins.menuItem({ plugin: { id: 'reviewer' } }, 'Broken', async () => { throw new Error('broken on purpose'); });
    view.runMenuItem(0, 'Broken', {});
    await new Promise((resolve) => setTimeout(resolve));
  } finally {
    console.warn = warn;
  }
  assert.ok(warnings.some((text) => text.includes('lsg plugin reviewer:') && text.includes('broken on purpose')), warnings);
});

test('a page menu item is listed in order and runs with the page name', async () => {
  const calls = [];
  const { host: plugins } = await live('', [], hostOf(calls));
  const view = globalThis.window.logseqGardenerLiveHost;
  const state = { plugin: { id: 'counter' } };
  const ran = [];
  plugins.pageMenuItem(state, 'Count words', ({ page }) => ran.push(['count', page]));
  plugins.pageMenuItem(state, 'Export', ({ page }) => ran.push(['export', page]));
  assert.deepEqual(view.pageMenuItems(), ['Count words', 'Export']);
  // The block menu's list stays apart.
  assert.deepEqual(view.menuItems(), []);
  view.runPageMenuItem(1, 'Export', 'fruit');
  await Promise.resolve();
  assert.deepEqual(ran, [['export', 'fruit']]);
  assert.deepEqual(calls, [{ page: 'fruit' }]);
});

test('a page menu item without a label or a callback adds nothing', async () => {
  const { host: plugins } = await live('', [], hostOf([]));
  const view = globalThis.window.logseqGardenerLiveHost;
  const state = { plugin: { id: 'counter' } };
  for (const [label, callback] of [['', () => {}], [3, () => {}], ['Steps', [['editor/insert', 'x']]], ['Nothing']]) {
    const remove = plugins.pageMenuItem(state, label, callback);
    assert.equal(typeof remove, 'function');
    remove();
  }
  assert.deepEqual(view.pageMenuItems(), []);
});

test('a removed page menu item, a changed label at its index, or no page runs nothing', async () => {
  const calls = [];
  const { host: plugins } = await live('', [], hostOf(calls));
  const view = globalThis.window.logseqGardenerLiveHost;
  const state = { plugin: { id: 'counter' } };
  const removeFirst = plugins.pageMenuItem(state, 'Count words', () => {});
  plugins.pageMenuItem(state, 'Export', () => {});
  removeFirst();
  assert.deepEqual(view.pageMenuItems(), ['Export']);
  view.runPageMenuItem(0, 'Count words', 'fruit');
  view.runPageMenuItem(1, 'Export', 'fruit');
  view.runPageMenuItem(0, 'Export', '');
  view.runPageMenuItem(0, 'Export', null);
  assert.deepEqual(calls, []);
});

test('a page menu item that rejects is logged under the plugin id', async () => {
  const { host: plugins } = await live('', [], hostOf([]));
  const view = globalThis.window.logseqGardenerLiveHost;
  const warnings = [];
  const warn = console.warn;
  console.warn = (...args) => warnings.push(args.join(' '));
  try {
    plugins.pageMenuItem({ plugin: { id: 'counter' } }, 'Broken', async () => { throw new Error('broken on purpose'); });
    view.runPageMenuItem(0, 'Broken', 'fruit');
    await new Promise((resolve) => setTimeout(resolve));
  } finally {
    console.warn = warn;
  }
  assert.ok(warnings.some((text) => text.includes('lsg plugin counter:') && text.includes('broken on purpose')), warnings);
});

test('a key takes one form, with mod for Command on macOS and Control elsewhere', async () => {
  const { keyForm } = await load();
  assert.equal(keyForm('Mod+Shift+E', true), 'mod+shift+e');
  assert.equal(keyForm('shift+cmd+e', true), 'mod+shift+e');
  assert.equal(keyForm('ctrl+e', true), 'ctrl+e');
  assert.equal(keyForm('ctrl+e', false), 'mod+e');
  assert.equal(keyForm('alt+ArrowUp', false), 'alt+up');
  assert.equal(keyForm('g n', false), 'g n');
  assert.equal(keyForm('mod++', true), 'mod++');
  assert.equal(keyForm('mod+shift+/', true), 'mod+shift+/');
  assert.equal(keyForm('', false), null);
});

test('a plugin key is refused when it types, edits, is a sequence, the view\'s or taken', async () => {
  const { keyRefusal } = await load();
  const own = new Set(['mod+enter']);
  const taken = new Set(['mod+shift+e']);
  assert.equal(keyRefusal('g n', own, taken), 'a key sequence');
  for (const key of ['e', 'shift+e', 'alt+e', 'alt+shift+e']) assert.equal(keyRefusal(key, own, taken), 'a key without Mod or Ctrl');
  assert.equal(keyRefusal('mod+left', own, taken), 'a key that moves the caret or deletes text');
  assert.equal(keyRefusal('mod+enter', own, taken), 'a key the live view or the browser uses');
  assert.equal(keyRefusal('mod+shift+e', own, taken), 'a key an earlier command has');
  assert.equal(keyRefusal('mod+alt+e', own, taken), null);
  assert.equal(keyRefusal('ctrl+shift+e', own, taken), null);
});

test('palette commands keep the keys they may take and run with the block names', async () => {
  // Sets up the page's globals; the module below gets a host that names blocks.
  await live('Plants');
  window.logseqGardenerLive.ownKeys = ['mod+enter'];
  const warnings = [];
  const warn = console.warn;
  console.warn = (...args) => warnings.push(args.join(' '));
  const calls = [];
  const names = new Map([['a', { uuid: null, line: 3, version: 4 }], ['b', { uuid: null, line: 5, version: 4 }]]);
  const core = { block: (element) => names.get(element) ?? null, call: (state, run, value) => run(value), active: [] };
  const { default: setup } = await load();
  const mod = setup(core);
  const first = { plugin: { id: 'one' } };
  const second = { plugin: { id: 'two' } };
  try {
    mod.palette(first, { key: 'count', label: 'Count words', keybinding: { binding: ['mod+shift+e', 'mod+enter'] } }, (value) => calls.push(value));
    const remove = mod.palette(second, { key: 'other', label: 'Other', keybinding: { binding: 'mod+shift+e', mode: 'editing' } }, () => {});
    assert.equal(mod.palette(first, { label: 'No key' }, () => {})(), undefined);
    assert.equal(mod.palette(first, { key: 'count', label: 'Same key' }, () => {})(), undefined);
    const listed = window.logseqGardenerLiveHost.palette();
    assert.deepEqual(listed.map(({ id, keys, mode }) => ({ id, keys, mode })), [
      { id: 'plugin.one/count', keys: ['mod+shift+e'], mode: 'global' },
      { id: 'plugin.two/other', keys: [], mode: 'editing' },
    ]);
    assert.equal(warnings.length, 3);
    listed[0].run({ element: 'a' });
    listed[0].run({ elements: ['a', 'b'] });
    listed[0].run();
    assert.deepEqual(calls, [
      { key: 'count', label: 'Count words', block: names.get('a'), blocks: [] },
      { key: 'count', label: 'Count words', block: null, blocks: [names.get('a'), names.get('b')] },
      { key: 'count', label: 'Count words', block: null, blocks: [] },
    ]);
    remove();
    assert.deepEqual(window.logseqGardenerLiveHost.palette().map((command) => command.id), ['plugin.one/count']);
  } finally {
    console.warn = warn;
  }
});

test('a shortcut key is Logseq\'s snake case of its binding', async () => {
  const { snakeCase } = await load();
  assert.equal(snakeCase('mod+shift+w'), 'mod_shift_w');
  assert.equal(snakeCase('mod+Shift+W'), 'mod_shift_w');
  assert.equal(snakeCase('mod+a,mod+b'), 'mod_a_mod_b');
  assert.equal(snakeCase('insertWeather'), 'insert_weather');
});

test('shortcuts bind keys the palette leaves out, and register nothing without a key', async () => {
  await live('Plants');
  window.logseqGardenerLive.ownKeys = ['mod+enter'];
  const warnings = [];
  const warn = console.warn;
  console.warn = (...args) => warnings.push(args.join(' '));
  const calls = [];
  const core = { block: () => null, call: (state, run, value) => run(value), active: [] };
  const { default: setup } = await load();
  const mod = setup(core);
  const one = { plugin: { id: 'one' } };
  try {
    const remove = mod.shortcut(one, 'mod+shift+w', (value) => calls.push(value));
    mod.shortcut(one, { mode: 'editing', binding: 'mod+alt+w' }, () => {}, { key: 'weather', label: 'Insert weather' });
    assert.equal(mod.shortcut(one, 'mod+enter', () => {})(), undefined);
    assert.equal(mod.shortcut(one, 'mod+shift+w', () => {})(), undefined);
    assert.equal(mod.shortcut(one, '', () => {})(), undefined);
    assert.equal(mod.shortcut(one, 'mod+shift+x', 'not a function')(), undefined);
    const listed = window.logseqGardenerLiveHost.palette();
    assert.deepEqual(listed.map(({ id, label, keys, mode, listed: shown }) => ({ id, label, keys, mode, shown })), [
      { id: 'plugin.one/$shortcut$mod_shift_w', label: '', keys: ['mod+shift+w'], mode: 'global', shown: false },
      { id: 'plugin.one/weather', label: 'Insert weather', keys: ['mod+alt+w'], mode: 'editing', shown: false },
    ]);
    assert.equal(warnings.length, 2);
    listed[0].run();
    assert.deepEqual(calls, [{ key: '$shortcut$mod_shift_w', label: '', block: null, blocks: [] }]);
    remove();
    assert.deepEqual(window.logseqGardenerLiveHost.palette().map((command) => command.id), ['plugin.one/weather']);
  } finally {
    console.warn = warn;
  }
});

// The current page, the block being edited and the selected blocks, which live.js reports
// through `focus` and the host names with `block`.
async function focused(focus, current = { id: 'project alpha', title: 'Project Alpha', url: '/project-alpha' }) {
  const asked = [];
  const { host: plugins } = await live('', [], {
    active: [],
    current: () => current,
    block: (element) => (element ? { uuid: null, line: element.line, version: 8 } : null),
  });
  globalThis.window.logseqGardenerLive.focus = () => focus;
  globalThis.fetch = async (request) => {
    asked.push(String(request));
    return { ok: true, json: async () => ({ page: { name: 'project alpha' } }) };
  };
  return { plugins, asked };
}

test('currentPage answers with getPage for the page shown', async () => {
  const { plugins, asked } = await focused({ editing: null, zoomed: null, selected: [] });
  assert.deepEqual(await plugins.currentPage(), { name: 'project alpha' });
  assert.equal(asked.length, 1);
  assert.match(asked[0], /^\/_lsg\/live\/page\?name=project%20alpha&/);
});

test('currentPage answers with the zoomed block, and null on a view with no page', async () => {
  const zoomed = await focused({ editing: null, zoomed: { line: 5 }, selected: [] });
  assert.deepEqual(await zoomed.plugins.currentPage(), { uuid: null, line: 5, version: 8 });
  assert.deepEqual(zoomed.asked, []);
  const list = await focused({ editing: null, zoomed: null, selected: [] }, { id: null, title: 'All pages', url: '/all-pages' });
  assert.equal(await list.plugins.currentPage(), null);
  assert.deepEqual(list.asked, []);
});

test('currentBlock answers with the edited block, else the first selected, else null', async () => {
  const editing = await focused({ editing: { line: 3 }, zoomed: null, selected: [] });
  assert.deepEqual(await editing.plugins.currentBlock(), { uuid: null, line: 3, version: 8 });
  const selected = await focused({ editing: null, zoomed: null, selected: [{ line: 3 }, { line: 7 }] });
  assert.deepEqual(await selected.plugins.currentBlock(), { uuid: null, line: 3, version: 8 });
  const none = await focused({ editing: null, zoomed: null, selected: [] });
  assert.equal(await none.plugins.currentBlock(), null);
});

test('selectedBlocks answers with the selected blocks in order, or null', async () => {
  const two = await focused({ editing: null, zoomed: null, selected: [{ line: 3 }, { line: 7 }] });
  const blocks = await two.plugins.selectedBlocks();
  assert.deepEqual(blocks, [{ uuid: null, line: 3, version: 8 }, { uuid: null, line: 7, version: 8 }]);
  assert.ok(Object.isFrozen(blocks));
  const none = await focused({ editing: null, zoomed: null, selected: [] });
  assert.equal(await none.plugins.selectedBlocks(), null);
});

test('a page without live.js focus answers null for the blocks', async () => {
  const { plugins } = await focused(undefined);
  delete globalThis.window.logseqGardenerLive.focus;
  assert.equal(await plugins.currentBlock(), null);
  assert.equal(await plugins.selectedBlocks(), null);
});

// Plugin settings: a settings file the fake server keeps, and the requests the host sends.
async function withSettings(text) {
  const server = { text, tag: text == null ? 'none' : 't0', writes: [], waiting: [] };
  globalThis.window = { logseqGardenerLive: { version: 4, source: 'pages/plants.md', token: 't' } };
  globalThis.addEventListener = () => {};
  const answer = (value) => ({ ok: true, json: async () => value });
  const file = () => ({ settings: { kanban: { text: server.text, tag: server.tag } } });
  globalThis.fetch = async (request, options = {}) => {
    const url = String(request);
    if (options.method === 'POST') {
      const body = JSON.parse(options.body);
      if (body.tag !== server.tag) return answer({ result: 'changed', text: server.text, tag: server.tag });
      server.writes.push(body.text);
      Object.assign(server, { text: body.text, tag: `t${server.writes.length}` });
      return answer({ result: 'saved', tag: server.tag });
    }
    if (url.includes('tags=')) return new Promise((done) => server.waiting.push(() => done(answer(file()))));
    return answer(file());
  };
  const { default: setup } = await load();
  const live = setup({ active: [] });
  await live.loadSettings('kanban');
  return { live, server };
}

test('merging settings merges objects and replaces arrays, as Logseq does', async () => {
  const { mergeSettings } = await load();
  const before = { tag: 'board', colors: { done: 'green' }, lanes: ['a', 'b'] };
  assert.deepEqual(mergeSettings(before, { colors: { todo: 'red' }, lanes: ['c'] }), { tag: 'board', colors: { done: 'green', todo: 'red' }, lanes: ['c'] });
  assert.deepEqual(before.colors, { done: 'green' });
});

test('settings read before setup, with the schema filling only missing keys', async () => {
  const { live, server } = await withSettings('{"tag": "board"}');
  assert.deepEqual(live.settings('kanban'), { tag: 'board' });
  live.useSettingsSchema('kanban', [{ key: 'tag', default: 'kanban' }, { key: 'columns', default: 3 }, { key: 'note' }]);
  assert.deepEqual(live.settings('kanban'), { tag: 'board', columns: 3 });
  assert.ok(Object.isFrozen(live.settings('kanban')));
  // As Logseq does, the defaults the file lacks are written to it.
  await new Promise((done) => setImmediate(done));
  assert.deepEqual(server.writes.map((text) => JSON.parse(text)), [{ tag: 'board', columns: 3 }]);
});

test('a schema whose defaults the file has writes nothing', async () => {
  const { live, server } = await withSettings('{"tag": "board"}');
  live.useSettingsSchema('kanban', [{ key: 'tag', default: 'kanban' }]);
  await new Promise((done) => setImmediate(done));
  assert.deepEqual(server.writes, []);
});

test('a plugin that doesn\'t listen holds no waiting request', async () => {
  const { server } = await withSettings('{"tag": "board"}');
  assert.equal(server.waiting.length, 0);
});

test('a save answer that arrives after a newer change keeps the newer change', async () => {
  const { live, server } = await withSettings('{"tag": "board"}');
  live.onSettingsChanged('kanban', () => {});
  const post = globalThis.fetch;
  globalThis.fetch = async (request, options = {}) => {
    const answer = await post(request, options);
    if (options.method === 'POST') {
      // Another program writes, and the waiting request brings it, before the answer arrives.
      Object.assign(server, { text: '{"tag": "people"}', tag: 'edited' });
      server.waiting.shift()();
      await new Promise((done) => setImmediate(done));
    }
    return answer;
  };
  assert.deepEqual(await live.updateSettings('kanban', { tag: 'projects' }), { saved: true });
  assert.deepEqual(live.settings('kanban'), { tag: 'people' });
});

test('a missing file reads as {}', async () => {
  const { live } = await withSettings(null);
  assert.deepEqual(live.settings('kanban'), {});
});

test('an update writes the merged file as Logseq does and tells listeners', async () => {
  const { live, server } = await withSettings('{"tag": "board", "colors": {"done": "green"}}');
  const heard = [];
  live.onSettingsChanged('kanban', (now, before) => heard.push([now, before]));
  assert.deepEqual(await live.updateSettings('kanban', { colors: { todo: 'red' } }), { saved: true });
  assert.deepEqual(server.writes, [JSON.stringify({ tag: 'board', colors: { done: 'green', todo: 'red' } }, null, 2)]);
  assert.deepEqual(heard, [[{ tag: 'board', colors: { done: 'green', todo: 'red' } }, { tag: 'board', colors: { done: 'green' } }]]);
});

test('an update after another program changed the file merges into that change', async () => {
  const { live, server } = await withSettings('{"tag": "board"}');
  Object.assign(server, { text: '{"tag": "projects", "columns": 2}', tag: 'other' });
  assert.deepEqual(await live.updateSettings('kanban', { columns: 4 }), { saved: true });
  assert.deepEqual(JSON.parse(server.writes[0]), { tag: 'projects', columns: 4 });
});

test('a file that holds no JSON object is never written', async () => {
  const { live, server } = await withSettings('not json');
  assert.deepEqual(live.settings('kanban'), {});
  assert.deepEqual(await live.updateSettings('kanban', { tag: 'x' }), { saved: false, reason: 'unreadable' });
  assert.deepEqual(server.writes, []);
});

test('a change made in another program reaches the listeners', async () => {
  const { live, server } = await withSettings('{"tag": "board"}');
  const heard = new Promise((done) => live.onSettingsChanged('kanban', (now) => done(now)));
  Object.assign(server, { text: '{"tag": "projects"}', tag: 'edited' });
  server.waiting.shift()();
  assert.deepEqual(await heard, { tag: 'projects' });
  assert.deepEqual(live.settings('kanban'), { tag: 'projects' });
});

test('showMsg and closeMsg reach the view and answer with a promise of the key', async () => {
  const { host } = await live('Plants');
  const calls = [];
  Object.assign(window.logseqGardenerLive, {
    showMsg: (...args) => (calls.push(['show', ...args]), args[2].key ?? 'lsg-msg-1'),
    closeMsg: (key) => calls.push(['close', key]),
  });
  const target = {};
  host.extend(target, 'copier', { commands: new Set() });
  const answer = target.showMsg('Copied 3 blocks');
  assert.ok(answer instanceof Promise);
  assert.equal(await answer, 'lsg-msg-1');
  assert.equal(await target.showMsg('Syncing', 'warning', { key: 'sync', timeout: 0 }), 'sync');
  assert.equal(await target.showMsg('x', 'error', 'not options'), 'lsg-msg-1');
  assert.equal(target.closeMsg('sync'), undefined);
  assert.deepEqual(calls, [
    ['show', 'Copied 3 blocks', undefined, {}],
    ['show', 'Syncing', 'warning', { key: 'sync', timeout: 0 }],
    ['show', 'x', 'error', {}],
    ['close', 'sync'],
  ]);
});

test('the settings form reads the schema and settings, and saves one key', async () => {
  const { live, server } = await withSettings('{"tag": "board", "colors": {"done": "green"}}');
  const view = globalThis.window.logseqGardenerLiveHost;
  assert.deepEqual(view.settingsPlugins(), []);
  live.useSettingsSchema('kanban', [{ key: 'tag', type: 'string', default: 'kanban' }, { key: 'colors', type: 'object', default: {} }]);
  assert.deepEqual(view.settingsPlugins(), ['kanban']);
  assert.equal(view.settingsForm('unknown'), null);
  const form = view.settingsForm('kanban');
  assert.deepEqual(form.schema.map((item) => item.key), ['tag', 'colors']);
  assert.deepEqual(form.settings(), { tag: 'board', colors: { done: 'green' } });
  const heard = [];
  const stop = form.listen((now) => heard.push(now.tag));
  // The form sets the key it changed, as Logseq's panel does.
  assert.deepEqual(await form.save('tag', 'projects'), { saved: true });
  assert.deepEqual(JSON.parse(server.writes.at(-1)), { tag: 'projects', colors: { done: 'green' } });
  assert.deepEqual(form.settings().tag, 'projects');
  stop();
  await form.save('tag', 'people');
  assert.deepEqual(heard, ['projects']);
});

test('showSettingsUI and hideSettingsUI open and close the view\'s form for the plugin', async () => {
  const { host } = await live('Plants');
  const calls = [];
  Object.assign(window.logseqGardenerLive, {
    showSettings: (id) => calls.push(['show', id]),
    hideSettings: (id) => calls.push(['hide', id]),
  });
  const target = {};
  host.extend(target, 'kanban', { commands: new Set() });
  assert.equal(target.showSettingsUI(), undefined);
  assert.equal(target.hideSettingsUI(), undefined);
  assert.deepEqual(calls, [['show', 'kanban'], ['hide', 'kanban']]);
});

test('a settings description draws its Markdown as marked does in Logseq', async () => {
  const { markdownHtml } = await load();
  assert.equal(
    markdownHtml('Use **bold**, *it*, ~~gone~~ and `code`. See [docs](https://example.com "Docs") or https://example.com/a.'),
    '<p>Use <strong>bold</strong>, <em>it</em>, <del>gone</del> and <code>code</code>. See <a href="https://example.com" title="Docs">docs</a> or <a href="https://example.com/a">https://example.com/a</a>.</p>\n',
  );
  assert.equal(markdownHtml('one\ntwo  \nthree'), '<p>one\ntwo<br>\nthree</p>\n');
  assert.equal(markdownHtml('- a\n- b\n  more\n\n3. three'), '<ul>\n<li>a</li>\n<li>b\nmore</li>\n</ul>\n<ol start="3">\n<li>three</li>\n</ol>\n');
  assert.equal(markdownHtml('- a\n\n- b'), '<ul>\n<li>\n<p>a</p>\n</li>\n<li>\n<p>b</p>\n</li>\n</ul>\n');
  assert.equal(markdownHtml('## Look\n\n> quoted\n\n```js\n1 < 2\n```\n\n---'), '<h2>Look</h2>\n<blockquote>\n<p>quoted</p>\n</blockquote>\n<pre><code class="language-js">1 &lt; 2\n</code></pre>\n<hr>\n');
  assert.equal(markdownHtml('snake_case_name, \\*plain\\* and ![logo](logo.png) <me@example.com>'), '<p>snake_case_name, *plain* and <img src="logo.png" alt="logo"> <a href="mailto:me@example.com">me@example.com</a></p>\n');
});

test('a settings description keeps its own HTML for the cleaner, and escapes its text', async () => {
  const { markdownHtml } = await load();
  assert.equal(markdownHtml('Press <kbd>Ctrl</kbd> & go'), '<p>Press <kbd>Ctrl</kbd> &amp; go</p>\n');
  assert.equal(markdownHtml('a < b > c'), '<p>a &lt; b &gt; c</p>\n');
  assert.equal(markdownHtml('[x](javascript:alert("1"))'), '<p><a href="javascript:alert(&quot;1&quot;)">x</a></p>\n');
  assert.equal(markdownHtml(42), '');
});

test('the cleaner keeps only web and mail addresses', async () => {
  const { safeAddress } = await load();
  for (const address of ['https://example.com', 'http://x', 'mailto:me@example.com', 'logo.png', '/a', '#top', '?q=1']) assert.equal(safeAddress(address), true, address);
  for (const address of ['javascript:alert(1)', ' JavaScript:x', 'java\tscript:x', 'data:text/html,x', 'vbscript:x', 'file:///etc']) assert.equal(safeAddress(address), false, address);
});

test('a batch tree becomes blocks with depths and property lines, as insertBatchBlock writes them', async () => {
  const { batchBlocks } = await load();
  assert.deepEqual(
    batchBlocks([{ content: 'Read', properties: { 'Due Date': '2027-01-05', tags: ['book', '[[later]]', 'book'] }, children: [{ content: 'y\n' }] }, { content: 'z' }]),
    [{ depth: 0, content: 'Read\ndue-date:: 2027-01-05\ntags:: [[book]], [[later]]' }, { depth: 1, content: 'y' }, { depth: 0, content: 'z' }],
  );
  assert.deepEqual(batchBlocks({ content: 'one' }), [{ depth: 0, content: 'one' }], 'one block without a list');
});

test('a batch keeps an id only with keepUUID', async () => {
  const { batchBlocks } = await load();
  const block = { content: `Read\nid:: ${UUID}`, properties: { id: 'other' } };
  assert.deepEqual(batchBlocks([block]), [{ depth: 0, content: 'Read' }]);
  assert.deepEqual(batchBlocks([{ content: 'Read', properties: { id: UUID } }], true), [{ depth: 0, content: `Read\nid:: ${UUID}` }]);
  assert.deepEqual(batchBlocks([{ content: `Read\nnote\nid:: ${UUID}` }]), [{ depth: 0, content: 'Read\nnote' }], 'an id:: line anywhere goes');
  assert.equal(batchBlocks([{ content: 'Read', properties: { id: 'not-a-uuid' } }], true), null, 'a kept id must be a UUID');
});

test('a batch without blocks, or with a block that has no text, is refused', async () => {
  const { batchBlocks } = await load();
  assert.equal(batchBlocks([]), null);
  assert.equal(batchBlocks([{ content: 'a', children: [{ properties: {} }] }]), null);
  assert.equal(batchBlocks([{ content: 'a', properties: { note: 'two\nlines' } }]), null);
});
