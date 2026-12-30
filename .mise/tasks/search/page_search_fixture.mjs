// Writes tests/page-search/fixture.json: the pages Logseq 0.10.15 lists for each query, made
// with the libraries Logseq itself runs, Fuse.js 6.4.6 and remove-accents 0.4.2. The Rust
// port (logseq_gardener_sdk::page_search) and the browser port (site/page-search.js) must
// return the same lists. `mise run search:page-fixture` downloads the two packages and runs
// this file.
//
// Each step below follows Logseq 0.10.15's source:
// - the index: frontend/search/db.cljs, make-pages-title-indice! and original-page-name->index,
//   over frontend/db/model.cljs get-pages, in hash set order (hashSetOrder below)
// - the search: frontend/search.cljs, page-search, clean-str and exact-matched?
// - the menus' sort: frontend/components/editor.cljs, page-search
// - normalizing: frontend/util.cljc, search-normalize, and
//   logseq/graph_parser/util.cljs, page-name-sanity-lc
import { createRequire } from 'node:module';
import { readFileSync, writeFileSync } from 'node:fs';
import { parseArgs } from 'node:util';

const { values } = parseArgs({
  options: {
    fuse: { type: 'string' },
    accents: { type: 'string' },
    names: { type: 'string' },
    output: { type: 'string' },
  },
});
const require = createRequire(import.meta.url);
const Fuse = require(`${values.fuse}/dist/fuse.common.js`);
const removeAccents = require(values.accents);

const searchNormalize = (s) => removeAccents(s.toLowerCase().normalize('NFKC'));
const cleanStr = (s) => s.toLowerCase().replace(/[[ \\/_\]()]+/g, '');
const isBlank = (s) => s.trim() === '';
// ClojureScript's seq of a string walks UTF-16 code units, as split('') does.
const exactMatched = (q, match) => {
  let rest = searchNormalize(match).split('');
  for (const char of searchNormalize(q).split('')) {
    const at = rest.indexOf(char);
    if (at < 0) return false;
    rest = rest.slice(at + 1);
  }
  return true;
};

// Logseq's index lists page names in the order of a ClojureScript hash set of one-name
// vectors, the result of the Datascript query in frontend/db/model.cljs get-pages (Datascript
// 1.5.3 collects a result with (into #{} (map vec) ...)). The set lists its members by their
// hash, five bits at a time from the lowest. The hash is ClojureScript 1.11's: hash-string*,
// m3-hash-int, hash-ordered-coll and mix-collection-hash in cljs/core.cljs.
const imul = Math.imul;
const rotl = (x, n) => (x << n) | (x >>> (32 - n));
const mixK1 = (k1) => imul(rotl(imul(k1 | 0, 0xcc9e2d51 | 0), 15), 0x1b873593 | 0);
const mixH1 = (h1, k1) => (imul(rotl((h1 | 0) ^ (k1 | 0), 13), 5) + (0xe6546b64 | 0)) | 0;
function fmix(h1, len) {
  h1 = (h1 | 0) ^ len;
  h1 ^= h1 >>> 16; h1 = imul(h1, 0x85ebca6b | 0);
  h1 ^= h1 >>> 13; h1 = imul(h1, 0xc2b2ae35 | 0);
  return h1 ^ (h1 >>> 16);
}
function stringHash(s) {
  let h = 0;
  for (let i = 0; i < s.length; i++) h = imul(31, h) + s.charCodeAt(i);
  return h === 0 ? 0 : fmix(mixH1(0, mixK1(h)), 4);
}
const vectorHash = (s) => fmix(mixH1(0, mixK1((imul(31, 1) + stringHash(s)) | 0)), 1);
const hashPieces = (h) => [0, 5, 10, 15, 20, 25, 30].map((shift) => (h >>> shift) & 31);
function hashSetOrder(list) {
  const keyed = list.map((name, at) => ({ name, at, pieces: hashPieces(vectorHash(name)) }));
  keyed.sort((a, b) => {
    for (let i = 0; i < a.pieces.length; i++) if (a.pieces[i] !== b.pieces[i]) return a.pieces[i] - b.pieces[i];
    return a.at - b.at;
  });
  return keyed.map(({ name }) => name);
}

const names = readFileSync(values.names, 'utf8').split('\n').slice(0, -1);
const indice = new Fuse(
  hashSetOrder(names).filter((name) => !isBlank(name)).map((p) => ({ name: searchNormalize(p), 'original-name': p })),
  { keys: ['name'], shouldSort: true, tokenize: true, distance: 1024, threshold: 0.5, minMatchCharLength: 1 },
);

function pageSearch(input, limit = 100) {
  const q = cleanStr(searchNormalize(input));
  if (isBlank(q)) return [];
  const result = indice.search(q, { limit });
  const seen = new Set();
  const distinct = [];
  for (const { item } of result) {
    const key = item.name.trim();
    if (seen.has(key)) continue;
    seen.add(key);
    distinct.push(item['original-name'].trim());
  }
  return [...new Set(distinct)].filter((name) => exactMatched(q, name));
}

const sanityLc = (s) => {
  let lower = s.toLowerCase();
  if (lower.startsWith('/')) lower = lower.slice(1);
  if (lower.endsWith('/')) lower = lower.slice(0, -1);
  return lower.normalize('NFC');
};
const startsWithCi = (str, prefix) => str.slice(0, prefix.length).toLowerCase() === prefix.toLowerCase();
const compare = (a, b) => (a < b ? -1 : a > b ? 1 : 0);

// The menu's order without the new-page row, which an editor does not list.
function menuOrder(found, q) {
  if (isBlank(q)) return [];
  if (found.map(sanityLc).includes(sanityLc(q.trim()))) {
    return [...found].sort((a, b) => a.length - b.length || compare(a, b));
  }
  const later = (m) => (startsWithCi(m, q) ? 0 : 1);
  return [...found].sort((a, b) => later(a) - later(b) || a.length - b.length || compare(a, b));
}

// Queries: prefixes of a spread of names, the same with a typo or without spaces, and
// cases for accents, letter case, long text, namespaces and characters outside ASCII.
const queries = new Set([
  'log', 'Log', 'mise file task', 'mise file tasks', 'Fruit/', 'fruit/ap', '/fruit', 'tmx', 'tmux', 'tmux.conf',
  'cafe', 'CAFÉ', 'creme brulee', 'aeroskobing', 'strasse', 'istanbul', 'σοφια', '東京', '渋谷', '🍎', 'apple',
  'padded', 'a/b/c', 'an extremely long page name that goes well past the thirty-two',
  'An extremely long page name that goes well past the thirty-two character limit of Fuse', 'x', 'under score',
  'parenthesized bracketed', 'fine', 'fullwidth', ' ', '', 'zz', 'qqqqq', 'lgsq', 'logseq/', 'my/ai/rule',
]);
for (let at = 0; at < names.length; at += 47) {
  const name = names[at];
  for (const length of [1, 2, 3, 5, 8, 13, 21]) queries.add(name.slice(0, length));
  queries.add(name);
  queries.add(name.replace(/ /g, ''));
  if (name.length > 4) queries.add(name.slice(0, 2) + name.slice(3, 9));
}

// Names are written as their line numbers in names.txt, counted from 0.
const number = new Map(names.map((name, at) => [name.trim(), at]));
const entries = [...queries].map((query) => {
  const found = pageSearch(query);
  return { query, found: found.map((n) => number.get(n)), menu: menuOrder(found, query).map((n) => number.get(n)) };
});
const lines = entries.map((entry) => '  ' + JSON.stringify(entry)).join(',\n');
writeFileSync(
  values.output,
  `{"libraries": {"fuse.js": "6.4.6", "remove-accents": "0.4.2"}, "logseq": "0.10.15", "queries": [\n${lines}\n]}\n`,
);
console.log(`${entries.length} queries over ${names.length} names`);
