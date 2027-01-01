// The live host module's property calls: the text they write and the results they settle with.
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
      const answer = answers.shift() ?? { text: content };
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
  assert.deepEqual(sent, [{ source: 'pages/plants.md', line: 3, version: 4, content: `Water the plants\nid:: ${UUID}\nstatus:: done` }]);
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
