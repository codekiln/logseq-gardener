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
async function live(content, answers = []) {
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
  return { host: setup({ active: [] }), sent };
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
