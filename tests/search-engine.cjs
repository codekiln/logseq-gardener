// The browser search engine as the publisher writes it (site/search.rs engine()): search.mjs
// with the shared fuzzy score and Logseq's page search, with its accent table, spliced in.
const { readFileSync } = require('node:fs');
const path = require('node:path');

const site = path.join(__dirname, '../crates/logseq-gardener-sdk/src/site');
const read = name => readFileSync(path.join(site, name), 'utf8');

function engineSource() {
  const words = JSON.parse(read('remove-accents.json')).flat().join(' ');
  const accents = `const ACCENT_PAIRS = ${JSON.stringify(words)};`;
  const pageSearch = read('page-search.js').replace('// __LSG_ACCENTS__', () => accents);
  return read('search.mjs')
    .replace('// __LSG_FUZZY__', () => read('fuzzy.js'))
    .replace('// __LSG_PAGE_SEARCH__', () => pageSearch);
}

const importEngine = () => import('data:text/javascript;base64,' + Buffer.from(engineSource()).toString('base64'));

module.exports = { engineSource, importEngine };
