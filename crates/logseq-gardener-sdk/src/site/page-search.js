// Logseq 0.10.15's page search (frontend/search.cljs page-search over a Fuse.js 6.4.6 index),
// the port the SDK's page_search module also is: the pages Logseq's search dialog lists
// for a query, in its order. tests/page-search/fixture.json, made with Fuse.js itself,
// keeps this port, the Rust port and Logseq the same.
// __LSG_ACCENTS__
const PAGE_LIMIT = 100;
const PAGE_THRESHOLD = 0.5;
const PAGE_DISTANCE = 1024;
const MAX_BITS = 32;

// remove-accents 0.4.2: each listed sequence replaced, trying the entries in their order.
const ACCENTS = new Map();
const ACCENT_WORDS = ACCENT_PAIRS.split(' ');
for (let at = 0; at < ACCENT_WORDS.length; at += 2) {
  const from = ACCENT_WORDS[at];
  const to = ACCENT_WORDS[at + 1];
  const first = from[0];
  if (!ACCENTS.has(first)) ACCENTS.set(first, []);
  ACCENTS.get(first).push([from, to]);
}
function removeAccents(text) {
  let out = '';
  for (let at = 0; at < text.length;) {
    const entry = (ACCENTS.get(text[at]) || []).find(([from]) => text.startsWith(from, at));
    if (entry) { out += entry[1]; at += entry[0].length; } else { out += text[at]; at += 1; }
  }
  return out;
}
// util/search-normalize with accents removed, and clean-str for a query.
const searchNormalize = (text) => removeAccents(text.toLowerCase().normalize('NFKC'));
const cleanQuery = (text) => searchNormalize(text).toLowerCase().replace(/[[ \\/_\]()]+/g, '');

function pageEntry(name) {
  if (name.trim() === '') return null;
  const normalized = searchNormalize(name);
  const words = (normalized.match(/[^ ]+/g) || ['']).length;
  return { normalized, lower: normalized.toLowerCase(), trimmed: normalized.trim(), norm: Math.round((1 / Math.sqrt(words)) * 1000) / 1000 };
}

// ClojureScript 1.11's hash of the vector [name]. Logseq's index comes from a Datascript
// query, whose result is a ClojureScript hash set; the set lists its members by their hash,
// five bits at a time from the lowest, and Fuse.js breaks a tie between two scores by that
// order. The SDK's page_search::index_place is the same.
const mixK1 = (k1) => Math.imul((Math.imul(k1 | 0, 0xcc9e2d51 | 0) << 15) | (Math.imul(k1 | 0, 0xcc9e2d51 | 0) >>> 17), 0x1b873593 | 0);
function mixH1(h1, k1) {
  const x = (h1 | 0) ^ (k1 | 0);
  return (Math.imul((x << 13) | (x >>> 19), 5) + (0xe6546b64 | 0)) | 0;
}
function fmix(h1, length) {
  h1 = (h1 | 0) ^ length;
  h1 ^= h1 >>> 16; h1 = Math.imul(h1, 0x85ebca6b | 0);
  h1 ^= h1 >>> 13; h1 = Math.imul(h1, 0xc2b2ae35 | 0);
  return h1 ^ (h1 >>> 16);
}
function stringHash(text) {
  let hash = 0;
  for (let at = 0; at < text.length; at += 1) hash = Math.imul(31, hash) + text.charCodeAt(at);
  return hash === 0 ? 0 : fmix(mixH1(0, mixK1(hash)), 4);
}
function indexPlace(name) {
  const hash = fmix(mixH1(0, mixK1((31 + stringHash(name)) | 0)), 1);
  let place = 0;
  for (let shift = 0; shift < 32; shift += 5) {
    const bits = shift === 30 ? 2 : 5;
    place = place * (1 << bits) + ((hash >>> shift) & ((1 << bits) - 1));
  }
  return place;
}

/**
 * Index page names. A name's number in every answer is its place in `names`; ties between
 * scores go to the name earlier in Logseq's index.
 */
export function pageSearchIndex(names) {
  const index = names.map(pageEntry);
  const places = names.map(indexPlace);
  const order = names.map((_, at) => at).sort((a, b) => places[a] - places[b] || a - b);
  order.forEach((at, rank) => { if (index[at]) index[at].rank = rank; });
  index.order = order.filter((at) => index[at]);
  return index;
}

function computeScore(errors, patternLen, current, expected) {
  return errors / patternLen + Math.abs(expected - current) / PAGE_DISTANCE;
}

// Bitap's two rows, kept between names. Int32Array entries start at 0, as unset array
// entries read in a bitwise operation, and store values as JavaScript's 32-bit operators
// produce them.
let rows = [new Int32Array(64), new Int32Array(64)];
function row(at, size) {
  if (rows[at].length < size) rows[at] = new Int32Array(size * 2);
  return rows[at];
}

// Fuse.js's Bitap search for one piece of the pattern, step for step.
function bitap(text, pattern, mask, location) {
  const patternLen = pattern.length;
  const textLen = text.length;
  const expected = Math.max(0, Math.min(location, textLen));
  let threshold = PAGE_THRESHOLD;
  let bestLocation = expected;
  let index;
  while ((index = text.indexOf(pattern, bestLocation)) > -1) {
    threshold = Math.min(computeScore(0, patternLen, index, expected), threshold);
    bestLocation = index + patternLen;
  }
  bestLocation = -1;
  let finalScore = 1;
  let binMax = patternLen + textLen;
  const top = 1 << (patternLen - 1);
  let bits = row(0, binMax + 2);
  let last = row(1, binMax + 2);
  last.fill(0, 0, binMax + 2);
  for (let i = 0; i < patternLen; i += 1) {
    let binMin = 0;
    let binMid = binMax;
    while (binMin < binMid) {
      if (computeScore(i, patternLen, expected + binMid, expected) <= threshold) binMin = binMid;
      else binMax = binMid;
      binMid = Math.floor((binMax - binMin) / 2 + binMin);
    }
    binMax = binMid;
    let start = Math.max(1, expected - binMid + 1);
    const finish = Math.min(expected + binMid, textLen) + patternLen;
    bits.fill(0, 0, finish + 2);
    bits[finish + 1] = (1 << i) - 1;
    for (let j = finish; j >= start; j -= 1) {
      const current = j - 1;
      const charMatch = current < textLen ? mask(text.charCodeAt(current)) : 0;
      bits[j] = ((bits[j + 1] << 1) | 1) & charMatch;
      if (i) bits[j] |= ((last[j + 1] | last[j]) << 1) | 1 | last[j + 1];
      if (bits[j] & top) {
        finalScore = computeScore(i, patternLen, current, expected);
        if (finalScore <= threshold) {
          threshold = finalScore;
          bestLocation = current;
          if (bestLocation <= expected) break;
          start = Math.max(1, 2 * expected - bestLocation);
        }
      }
    }
    if (computeScore(i + 1, patternLen, expected, expected) > threshold) break;
    // This row is the next level's previous row; the other is cleared before use.
    [bits, last] = [last, bits];
  }
  return { isMatch: bestLocation >= 0, score: Math.max(0.001, finalScore) };
}

// Each code unit's bits in the pattern, as Fuse.js's createPatternAlphabet.
function maskOf(pattern) {
  const ascii = new Int32Array(128);
  const other = new Map();
  for (let i = 0; i < pattern.length; i += 1) {
    const unit = pattern.charCodeAt(i);
    const bit = 1 << (pattern.length - i - 1);
    if (unit < 128) ascii[unit] |= bit;
    else other.set(unit, (other.get(unit) || 0) | bit);
  }
  return (unit) => (unit < 128 ? ascii[unit] : other.get(unit) || 0);
}

function searcher(query) {
  const pattern = query.toLowerCase();
  const chunks = [];
  const add = (piece, start) => chunks.push({ piece, mask: maskOf(piece), start });
  if (pattern.length > MAX_BITS) {
    const remainder = pattern.length % MAX_BITS;
    const end = pattern.length - remainder;
    for (let i = 0; i < end; i += MAX_BITS) add(pattern.substr(i, MAX_BITS), i);
    if (remainder) add(pattern.substr(pattern.length - MAX_BITS), pattern.length - MAX_BITS);
  } else if (pattern.length) add(pattern, 0);
  return (text) => {
    if (pattern === text) return 0;
    let total = 0;
    let matched = false;
    for (const { piece, mask, start } of chunks) {
      const { isMatch, score } = bitap(text, piece, mask, start);
      matched = matched || isMatch;
      total += score;
    }
    return matched ? total / chunks.length : null;
  };
}

// exact-matched?: the query's code units appear in order in the name.
function inOrder(query, name) {
  let at = 0;
  for (const unit of query) {
    at = name.indexOf(unit, at);
    if (at < 0) return false;
    at += 1;
  }
  return true;
}

// How many of each query character a name must hold: each one the name lacks costs Bitap an
// error, so the score is at least the missing count over the query's length. Only for a
// query Bitap searches in one piece.
function leastScore(pattern) {
  if (pattern.length > MAX_BITS) return null;
  const needed = new Map();
  for (const unit of pattern) needed.set(unit, (needed.get(unit) || 0) + 1);
  return (text) => {
    const missing = new Map(needed);
    for (const unit of text) {
      const count = missing.get(unit);
      if (count) missing.set(unit, count - 1);
    }
    let errors = 0;
    for (const count of missing.values()) errors += count;
    return errors / pattern.length;
  };
}

// Fuse.js's order: lower score first, then lower place.
const before = (a, b) => (a.score === b.score ? a.rank < b.rank : a.score < b.score);

// The best `limit` so far in a heap with the worst on top.
function keepBest(heap, item, limit) {
  const swap = (i, j) => { [heap[i], heap[j]] = [heap[j], heap[i]]; };
  if (heap.length < limit) {
    heap.push(item);
    for (let i = heap.length - 1; i > 0;) {
      const parent = (i - 1) >> 1;
      if (!before(heap[parent], heap[i])) break;
      swap(i, parent); i = parent;
    }
    return;
  }
  if (!before(item, heap[0])) return;
  heap[0] = item;
  for (let i = 0; ;) {
    const left = 2 * i + 1, right = left + 1;
    let worst = i;
    if (left < heap.length && before(heap[worst], heap[left])) worst = left;
    if (right < heap.length && before(heap[worst], heap[right])) worst = right;
    if (worst === i) break;
    swap(i, worst); i = worst;
  }
}

/** The numbers of the names page-search returns for `query`, in Logseq's order. */
export function pageSearch(index, query, limit = PAGE_LIMIT) {
  const pattern = cleanQuery(query);
  if (pattern.trim() === '') return [];
  const score = searcher(pattern);
  const least = leastScore(pattern);
  const best = [];
  for (const at of index.order) {
    const entry = index[at];
    if (least) {
      const bound = least(entry.lower);
      // Names are visited in index order, so one that only ties the worst kept score loses.
      if (bound > PAGE_THRESHOLD || (best.length === limit && Math.pow(bound, entry.norm) >= best[0].score)) continue;
    }
    const found = score(entry.lower);
    if (found === null) continue;
    keepBest(best, { score: Math.pow(found === 0 ? Number.EPSILON : found, entry.norm), rank: entry.rank, at }, limit);
  }
  const scored = best.sort((a, b) => (before(a, b) ? -1 : 1));
  // exact-matched? normalizes the cleaned query once more.
  const ordered = searchNormalize(pattern);
  const seen = new Set();
  const result = [];
  for (const { at } of scored) {
    const entry = index[at];
    if (seen.has(entry.trimmed)) continue;
    seen.add(entry.trimmed);
    if (inOrder(ordered, entry.normalized)) result.push(at);
  }
  return result;
}
