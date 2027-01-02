// The live host's getBlock, getBlockProperties, getPreviousSiblingBlock and getNextSiblingBlock:
// the server's block, its children shallow or nested, its neighbors, and null when the
// argument names no block or the server gives no answer.
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const test = require('node:test');
const assert = require('node:assert/strict');

const url = pathToFileURL(path.join(__dirname, '../crates/logseq-gardener-lsp/src/features/live/host.mjs')).href;

const UUID = '6512a0f4-0000-4000-8000-000000000009';
const PAGE = { name: 'project alpha', originalName: 'Project Alpha' };
const name = (uuid) => ({ uuid, line: null, version: null });
const GRANDCHILD = { content: 'leaf', properties: {}, uuid: null, children: [], block: name(null), page: PAGE };
const CHILD = { content: 'child', properties: {}, uuid: null, children: [GRANDCHILD], block: name(null), page: PAGE };
const BLOCK = {
  content: `TODO Write the plan\nid:: ${UUID}\nstatus:: active`,
  properties: { id: UUID, status: 'active' },
  uuid: UUID,
  children: [CHILD],
  block: name(UUID),
  page: PAGE,
};
const BEFORE = { content: 'Tasks', properties: {}, uuid: null, children: [CHILD], block: name(null), page: PAGE };

async function setup({ answer = { block: BLOCK, previous: BEFORE, next: null }, ok = true } = {}) {
  const asked = [];
  globalThis.window = { logseqGardenerLive: { version: 4, source: 'pages/plants.md', token: 't' } };
  globalThis.addEventListener = () => {};
  globalThis.fetch = async (request, options) => {
    asked.push({ request: String(request), token: options?.headers?.['X-Lsg-Live-Token'] });
    if (ok === 'throw') throw new Error('offline');
    return { ok, json: async () => answer };
  };
  const { default: make } = await import(url);
  const calls = {};
  make({ active: [] }).extend(calls, 'blocks', { commands: new Set() });
  return { calls, asked };
}

test('getBlock asks for the uuid and lists the children as Logseq does without includeChildren', async () => {
  const { calls, asked } = await setup();
  const block = await calls.getBlock(UUID);
  assert.deepEqual(block, { ...BLOCK, children: [['uuid', null]] });
  assert.ok(Object.isFrozen(block));
  assert.deepEqual(asked, [{ request: `/_lsg/live/block-tree?uuid=${UUID}&source=pages%2Fplants.md`, token: 't' }]);
});

test('getBlock with includeChildren answers the nested children', async () => {
  const { calls } = await setup();
  const block = await calls.getBlock(UUID, { includeChildren: true });
  assert.deepEqual(block, BLOCK);
  assert.ok(Object.isFrozen(block.children[0].children[0]));
});

test('a name without a uuid asks for its line on the shown page', async () => {
  const { calls, asked } = await setup();
  await calls.getBlock({ uuid: null, line: 3, version: 2 });
  assert.equal(asked[0].request, '/_lsg/live/block-tree?line=3&version=2&source=pages%2Fplants.md');
});

test("getBlockProperties answers the block's properties", async () => {
  const { calls } = await setup();
  assert.deepEqual(await calls.getBlockProperties(UUID), { id: UUID, status: 'active' });
});

test('the sibling calls answer the blocks beside it, or null', async () => {
  const { calls } = await setup();
  assert.deepEqual(await calls.getPreviousSiblingBlock(UUID), { ...BEFORE, children: [['uuid', null]] });
  assert.equal(await calls.getNextSiblingBlock(UUID), null);
});

test('each call settles with null for a bad argument, no block or no answer', async () => {
  for (const options of [{ ok: false }, { ok: 'throw' }, { answer: { block: null, previous: null, next: null } }]) {
    const { calls } = await setup(options);
    assert.equal(await calls.getBlock(UUID), null);
    assert.equal(await calls.getBlockProperties(UUID), null);
    assert.equal(await calls.getPreviousSiblingBlock(UUID), null);
    assert.equal(await calls.getNextSiblingBlock(UUID), null);
  }
  const { calls, asked } = await setup();
  for (const bad of [42, null, undefined, '', { line: 3 }]) assert.equal(await calls.getBlock(bad), null);
  assert.equal(asked.length, 0);
});
