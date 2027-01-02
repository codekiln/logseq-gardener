// The order of the live host's calls: each list a new call extends stays alphabetical, so two
// pull requests that each add a call change different lines.
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const test = require('node:test');
const assert = require('node:assert/strict');

const root = path.join(__dirname, '..');
const liveHost = path.join(root, 'crates/logseq-gardener-lsp/src/features/live/host.mjs');
const siteHost = path.join(root, 'crates/logseq-gardener-sdk/src/site/host.mjs');

const sorted = (names) => [...names].sort();

async function setup() {
  globalThis.window = { logseqGardenerLive: { version: 4, source: 'pages/plants.md', token: 't' } };
  globalThis.addEventListener = () => {};
  const { default: make } = await import(pathToFileURL(liveHost).href);
  return make({ active: [] });
}

test('the live host module returns its calls in alphabetical order', async () => {
  const names = Object.keys(await setup());
  assert.deepEqual(names, sorted(names));
});

test('extend adds its calls in alphabetical order', async () => {
  const target = {};
  (await setup()).extend(target, 'layout', { commands: new Set() });
  const names = Object.keys(target);
  assert.ok(names.length > 0);
  assert.deepEqual(names, sorted(names));
});

test("the site host lists the live view's calls in alphabetical order", () => {
  const source = fs.readFileSync(siteHost, 'utf8');
  const start = source.indexOf('    ...live && {\n');
  const end = source.indexOf('\n    },\n', start);
  assert.ok(start >= 0 && end > start, 'the live calls start with `...live && {` on a line of their own');
  const names = [...source.slice(start, end).matchAll(/^ {6}(\w+)[:(]/gm)].map((match) => match[1]);
  assert.ok(names.length > 0);
  assert.deepEqual(names, sorted(names));
});
