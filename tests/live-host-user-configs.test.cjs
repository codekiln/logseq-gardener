// The live host's getUserConfigs and getCurrentGraph: the server's settings, with the theme and
// the language the browser adds, and null when the server gives no answer.
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const test = require('node:test');
const assert = require('node:assert/strict');

const url = pathToFileURL(path.join(__dirname, '../crates/logseq-gardener-lsp/src/features/live/host.mjs')).href;

const CONFIGS = {
  preferredFormat: 'markdown',
  preferredWorkflow: 'todo',
  preferredTodo: 'TODO',
  preferredDateFormat: 'yyyy-MM-dd',
  preferredStartOfWeek: 0,
  currentGraph: 'logseq_local_/home/ada/notes',
  showBrackets: true,
  enabledJournals: true,
  enabledFlashcards: false,
  me: null,
};
const GRAPH = { url: 'logseq_local_/home/ada/notes', name: 'notes', path: '/home/ada/notes' };

async function setup({ answer = { configs: CONFIGS, graph: GRAPH }, ok = true, theme = 'dark', language = 'de-DE' } = {}) {
  const asked = [];
  globalThis.window = { logseqGardenerLive: { version: 4, source: 'pages/plants.md', token: 't' } };
  if (theme) globalThis.window.logseqGardenerTheme = { appearance: () => theme };
  globalThis.addEventListener = () => {};
  Object.defineProperty(globalThis, 'navigator', { value: { language }, configurable: true });
  globalThis.fetch = async (request, options) => {
    asked.push({ request: String(request), token: options?.headers?.['X-Lsg-Live-Token'] });
    if (ok === 'throw') throw new Error('offline');
    return { ok, json: async () => answer };
  };
  const { default: make } = await import(url);
  const calls = {};
  make({ active: [] }).extend(calls, 'configs', { commands: new Set() });
  return { calls, asked };
}

test("getUserConfigs answers the garden's settings with the theme and the language", async () => {
  const { calls, asked } = await setup();
  const configs = await calls.getUserConfigs();
  assert.deepEqual(configs, { preferredLanguage: 'de-DE', preferredThemeMode: 'dark', ...CONFIGS });
  assert.ok(Object.isFrozen(configs));
  assert.deepEqual(asked, [{ request: '/_lsg/live/configs', token: 't' }]);
});

test('getUserConfigs asks again on each call, so a changed setting shows', async () => {
  const { calls, asked } = await setup();
  await calls.getUserConfigs();
  await calls.getUserConfigs();
  assert.equal(asked.length, 2);
});

test('the theme falls back to the system theme when the view names none', async () => {
  const { calls } = await setup({ theme: null });
  globalThis.window.matchMedia = () => ({ matches: true });
  assert.equal((await calls.getUserConfigs()).preferredThemeMode, 'dark');
  globalThis.window.matchMedia = () => ({ matches: false });
  assert.equal((await calls.getUserConfigs()).preferredThemeMode, 'light');
});

test('getCurrentGraph answers the url, the folder name and the folder', async () => {
  const { calls } = await setup();
  const graph = await calls.getCurrentGraph();
  assert.deepEqual(graph, GRAPH);
  assert.ok(Object.isFrozen(graph));
});

test('each call settles with null when the server gives no answer', async () => {
  for (const options of [{ ok: false }, { ok: 'throw' }, { answer: {} }]) {
    const { calls } = await setup(options);
    assert.equal(await calls.getUserConfigs(), null);
    assert.equal(await calls.getCurrentGraph(), null);
  }
});
