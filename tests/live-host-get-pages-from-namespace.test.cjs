// host.getPagesFromNamespace and host.getPagesTreeFromNamespace: what the live host asks the
// server, and what a plugin gets back.
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const test = require('node:test');
const assert = require('node:assert/strict');

const liveHost = path.join(__dirname, '..', 'crates/logseq-gardener-lsp/src/features/live/host.mjs');

async function setup(reply) {
  const asked = [];
  globalThis.window = { logseqGardenerLive: { version: 4, source: 'pages/plants.md', token: 't' } };
  globalThis.addEventListener = () => {};
  globalThis.fetch = async (url, options) => {
    asked.push({ url, token: options.headers['X-Lsg-Live-Token'] });
    return reply();
  };
  const { default: make } = await import(pathToFileURL(liveHost).href);
  return { host: make({ active: [] }), asked };
}

const answer = (body) => () => ({ ok: true, json: async () => body });

test('getPagesFromNamespace asks for the flat list and answers the pages, frozen through', async () => {
  const pages = [{ name: 'books/fiction', namespace: { name: 'books' } }];
  const { host, asked } = await setup(answer({ pages }));
  const got = await host.getPagesFromNamespace('Books & Films');
  assert.deepEqual(asked, [{ url: '/_lsg/live/namespace?name=Books%20%26%20Films', token: 't' }]);
  assert.deepEqual(got, pages);
  assert.ok(Object.isFrozen(got) && Object.isFrozen(got[0]) && Object.isFrozen(got[0].namespace));
});

test('getPagesTreeFromNamespace asks for the tree', async () => {
  const pages = [{ name: 'books/fiction', children: [{ name: 'books/fiction/dune', children: [] }] }];
  const { host, asked } = await setup(answer({ pages }));
  const got = await host.getPagesTreeFromNamespace('books');
  assert.equal(asked[0].url, '/_lsg/live/namespace?name=books&tree=1');
  assert.deepEqual(got, pages);
  assert.ok(Object.isFrozen(got[0].children[0].children));
});

test('an empty name is still asked, as Logseq answers an empty list for it', async () => {
  const { host, asked } = await setup(answer({ pages: [] }));
  assert.deepEqual(await host.getPagesFromNamespace(''), []);
  assert.equal(asked.length, 1);
});

test('a name that is not a string gives null and asks nothing', async () => {
  const { host, asked } = await setup(answer({ pages: [] }));
  assert.equal(await host.getPagesFromNamespace(), null);
  assert.equal(await host.getPagesTreeFromNamespace(42), null);
  assert.equal(asked.length, 0);
});

test('a refusal or no answer gives null', async () => {
  const refused = await setup(() => ({ ok: false }));
  assert.equal(await refused.host.getPagesFromNamespace('books'), null);
  const broken = await setup(() => Promise.reject(new Error('offline')));
  assert.equal(await broken.host.getPagesTreeFromNamespace('books'), null);
});
