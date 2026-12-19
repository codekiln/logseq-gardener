// Runs tests/page-search/fixture.json, which `mise run search:page-fixture` makes with the
// Fuse.js and remove-accents releases Logseq 0.10.15 runs, against the browser's page search.
// crates/logseq-gardener-sdk/tests/page_search_fixture.rs runs it against the Rust port.
const test = require('node:test');
const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const path = require('node:path');

const { importEngine } = require('./search-engine.cjs');
const enginePromise = importEngine();
const read = name => readFileSync(path.join(__dirname, 'page-search', name), 'utf8');

test('the browser lists the pages Logseq lists, in its order', async () => {
  const { pageSearch, pageSearchIndex } = await enginePromise;
  const names = read('names.txt').split('\n').slice(0, -1);
  const index = pageSearchIndex(names);
  const { queries } = JSON.parse(read('fixture.json'));
  assert.ok(queries.length > 100);
  const wrong = queries.filter(({ query, found }) => JSON.stringify(pageSearch(index, query)) !== JSON.stringify(found));
  assert.deepEqual(wrong.map(entry => entry.query), []);
});
