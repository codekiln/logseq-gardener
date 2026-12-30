// The page-maturity first-party plugin's entry reading and label. .mise/tasks/plugins/browser-test.py checks
// the label and navigation in Chromium.
const test = require('node:test');
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const loaded = import(pathToFileURL(path.join(__dirname, '../crates/logseq-gardener-sdk/plugins/page-maturity/page-maturity.mjs')));

test('maturityStage names each stage with its description', async () => {
  const { maturityStage } = await loaded;
  assert.deepEqual(maturityStage({ stage: 'seedling' }),
    { stage: 'seedling', name: 'Seedling', description: 'An early, rough note.' });
  assert.deepEqual(maturityStage({ stage: 'budding' }),
    { stage: 'budding', name: 'Budding', description: 'A note that has been revised and clarified.' });
  assert.deepEqual(maturityStage({ stage: 'evergreen' }),
    { stage: 'evergreen', name: 'Evergreen', description: 'A reasonably complete note that may still change.' });
});

test('maturityStage gives no stage for a page without an entry or a malformed one', async () => {
  const { maturityStage } = await loaded;
  for (const metadata of [{}, undefined, null, { stage: 'ripe' }, { stage: 'Budding' }, { stage: 7 },
    { stage: 'toString' }, { stage: '__proto__' }]) {
    assert.equal(maturityStage(metadata), null, JSON.stringify(metadata));
  }
});

/** A minimal document: a main holding an h1, with elements that record their children. */
function fakeDocument(withHeading = true) {
  const make = (tag) => ({
    tag, className: '', title: '', textContent: '', children: [], after: null,
    append(...nodes) { this.children.push(...nodes); },
  });
  const heading = make('h1');
  heading.after = (node) => { heading.next = node; };
  const main = { querySelector: (selector) => (selector === ':scope > h1' && withHeading ? heading : null) };
  return { doc: { createElement: make }, main, heading };
}

test('drawLabel puts the stage and its description after the title', async () => {
  const { drawLabel, maturityStage } = await loaded;
  const { doc, main, heading } = fakeDocument();
  const label = drawLabel(doc, main, maturityStage({ stage: 'budding' }));
  assert.equal(heading.next, label);
  assert.equal(label.className, 'lsg-maturity lsg-maturity-budding');
  assert.equal(label.title, 'A note that has been revised and clarified.');
  assert.deepEqual(label.children.map((c) => [c.className, c.textContent]), [
    ['lsg-maturity-stage', 'Budding'],
    ['lsg-maturity-description', ': A note that has been revised and clarified.'],
  ]);
});

test('drawLabel draws nothing without a stage or a title', async () => {
  const { drawLabel, maturityStage } = await loaded;
  assert.equal(drawLabel(fakeDocument().doc, fakeDocument().main, null), null);
  const { doc, main } = fakeDocument(false);
  assert.equal(drawLabel(doc, main, maturityStage({ stage: 'seedling' })), null);
});
