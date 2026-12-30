//! Logseq 0.10.15's page search: the pages its `[[` menu, its `#` menu and its search dialog
//! list for the typed text, in the same order.
//!
//! Logseq keeps every page name in a [Fuse.js 6.4.6](https://github.com/krisk/Fuse/tree/v6.4.6)
//! index ([`make-pages-title-indice!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search/db.cljs#L101-L120)).
//! [`page-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/search.cljs#L136-L157)
//! asks that index for the best 100 names and keeps those that hold the typed characters in
//! order. The search dialog lists them in that order. The `[[` and `#` menus sort them again
//! ([`page-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L105-L148)):
//! a name equal to the typed text puts the shortest names first, and otherwise names that
//! start with the typed text come first, each group shortest first.
//!
//! [`PageSearch`] ports the index and its scoring, and [`menu_order`] the menus' sort, so
//! `lsg lsp` and the published search give the same answer as Logseq. `site/page-search.js`
//! is the same port for the browser, and `tests/page-search/fixture.json`, made with
//! Fuse.js itself, checks both.
//!
//! ```
//! use logseq_gardener_sdk::page_search::{PageSearch, menu_order};
//!
//! let names = ["mise/Q/If I place an executable file task in ~", "mise File Tasks"];
//! let search = PageSearch::new(names);
//! let found = search.search("mise file task", 100, |_| false);
//! let menu = menu_order(found, |at| names[at], "mise file task");
//! assert_eq!(names[menu[0]], "mise File Tasks");
//! ```

use std::cmp::Ordering;
use std::collections::{BTreeSet, BinaryHeap, HashMap};
use std::sync::LazyLock;

use unicode_normalization::UnicodeNormalization;

/// The most names Logseq asks its index for.
pub const LIMIT: usize = 100;

/// Fuse.js matches at most this many UTF-16 code units at a time and splits a longer
/// pattern into pieces of this length.
const MAX_BITS: usize = 32;
/// Logseq's index options: `:threshold 0.5`, `:distance 1024`, and Fuse.js's default
/// `location` of 0.
const THRESHOLD: f64 = 0.5;
const DISTANCE: f64 = 1024.0;
/// The fewest names worth a thread of their own.
const MIN_PIECE: usize = 2048;

/// The accent table's entries that start with one UTF-16 unit, each a sequence and its
/// replacement, in the table's order.
type AccentTable = HashMap<u16, Vec<(Vec<u16>, Vec<u16>)>>;

/// `remove-accents` 0.4.2's table, in its order, which Logseq applies to the query and to
/// every page name (`:feature/enable-search-remove-accents?` is on by default).
static ACCENTS: LazyLock<AccentTable> = LazyLock::new(|| {
    let pairs: Vec<(String, String)> =
        serde_json::from_str(include_str!("site/remove-accents.json")).expect("accent table");
    let mut table = AccentTable::new();
    for (from, to) in pairs {
        let from: Vec<u16> = from.encode_utf16().collect();
        table
            .entry(from[0])
            .or_default()
            .push((from, to.encode_utf16().collect()));
    }
    table
});

/// `remove-accents`: each listed sequence replaced, trying the table's entries in order at
/// each position, as its regular expression of alternatives does.
fn remove_accents(text: &[u16]) -> Vec<u16> {
    let mut out = Vec::with_capacity(text.len());
    let mut at = 0;
    while at < text.len() {
        let replaced = ACCENTS.get(&text[at]).and_then(|entries| {
            entries
                .iter()
                .find(|(from, _)| text[at..].starts_with(from))
        });
        match replaced {
            Some((from, to)) => {
                out.extend_from_slice(to);
                at += from.len();
            }
            None => {
                out.push(text[at]);
                at += 1;
            }
        }
    }
    out
}

/// Logseq's `util/search-normalize` with accents removed: lower case, NFKC, then
/// `remove-accents`, in UTF-16 code units as JavaScript holds strings.
pub fn search_normalize(text: &str) -> Vec<u16> {
    let folded: String = text.to_lowercase().nfkc().collect();
    remove_accents(&folded.encode_utf16().collect::<Vec<_>>())
}

/// Logseq's query: [`search_normalize`], then `clean-str`, which lower-cases again and drops
/// spaces, brackets, slashes, underscores and parentheses.
pub fn clean_query(text: &str) -> Vec<u16> {
    let normalized = String::from_utf16_lossy(&search_normalize(text));
    normalized
        .to_lowercase()
        .chars()
        .filter(|c| !"[ \\/_]()".contains(*c))
        .collect::<String>()
        .encode_utf16()
        .collect()
}

/// One name in the index: its normalized text, that text in lower case as Fuse.js compares
/// it, and Fuse.js's field-length norm.
#[derive(Debug, Clone)]
struct Entry {
    /// The name's place in Logseq's index, [`index_place`].
    place: u32,
    normalized: Box<[u16]>,
    /// The normalized text in lower case, or `None` when lower-casing changes nothing, as for
    /// almost every name, since [`search_normalize`] lower-cases first.
    lower: Option<Box<[u16]>>,
    /// Where the normalized text starts and ends without the white space at either end.
    trimmed: (u32, u32),
    norm: f64,
}

impl Entry {
    fn lower(&self) -> &[u16] {
        self.lower.as_deref().unwrap_or(&self.normalized)
    }

    fn trimmed(&self) -> &[u16] {
        &self.normalized[self.trimmed.0 as usize..self.trimmed.1 as usize]
    }
}

/// A name's place in Logseq's page index, as a number that sorts the same way.
///
/// Logseq builds the index from a Datascript query, [`get-pages`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L114-L122),
/// whose result is a ClojureScript hash set of one-name vectors
/// ([Datascript 1.5.3's `collect`](https://github.com/tonsky/datascript/blob/1.5.3/src/datascript/query.cljc#L855-L856)).
/// The set lists its members by their hash, five bits at a time from the lowest, so Fuse.js
/// breaks a tie between two scores by this order. The hash is ClojureScript 1.11's `hash` of
/// the vector `[name]`.
pub fn index_place(name: &str) -> u32 {
    let hash = vector_hash(name) as u32;
    // The five-bit pieces of the hash, lowest first, as the digits of one number.
    let mut place = 0u32;
    for shift in (0..32).step_by(5) {
        let bits = if shift == 30 { 2 } else { 5 };
        place = (place << bits) | ((hash >> shift) & ((1 << bits) - 1));
    }
    place
}

const M3_C1: i32 = 0xcc9e_2d51_u32 as i32;
const M3_C2: i32 = 0x1b87_3593_u32 as i32;

fn m3_mix_k1(k1: i32) -> i32 {
    k1.wrapping_mul(M3_C1).rotate_left(15).wrapping_mul(M3_C2)
}

fn m3_mix_h1(h1: i32, k1: i32) -> i32 {
    (h1 ^ k1)
        .rotate_left(13)
        .wrapping_mul(5)
        .wrapping_add(0xe654_6b64_u32 as i32)
}

fn m3_fmix(h1: i32, length: i32) -> i32 {
    let mut h1 = (h1 ^ length) as u32;
    h1 ^= h1 >> 16;
    h1 = h1.wrapping_mul(0x85eb_ca6b);
    h1 ^= h1 >> 13;
    h1 = h1.wrapping_mul(0xc2b2_ae35);
    h1 ^= h1 >> 16;
    h1 as i32
}

/// ClojureScript's `hash` of a string: `hash-string*`, Java's string hash over UTF-16 units
/// in JavaScript numbers, then `m3-hash-int`.
fn string_hash(text: &str) -> i32 {
    // `(+ (imul 31 hash) unit)` can pass 32 bits by a unit; the next `imul` and `m3-hash-int`
    // read the number as a 32-bit integer.
    let mut hash: i64 = 0;
    for unit in text.encode_utf16() {
        hash = i64::from(31i32.wrapping_mul(hash as i32)) + i64::from(unit);
    }
    let hash = hash as i32;
    if hash == 0 {
        return 0;
    }
    m3_fmix(m3_mix_h1(0, m3_mix_k1(hash)), 4)
}

/// ClojureScript's `hash` of the vector `[text]`: `hash-ordered-coll` and
/// `mix-collection-hash`.
fn vector_hash(text: &str) -> i32 {
    let basis = 31i32.wrapping_add(string_hash(text));
    m3_fmix(m3_mix_h1(0, m3_mix_k1(basis)), 1)
}

/// Fuse.js's field-length norm, `1 / sqrt(words)` rounded to three decimals, where a word is
/// a run of characters other than a space.
fn field_norm(normalized: &[u16]) -> f64 {
    let space = u16::from(b' ');
    let words = normalized
        .split(|unit| *unit == space)
        .filter(|word| !word.is_empty())
        .count()
        .max(1);
    (1.0 / (words as f64).sqrt() * 1000.0).round() / 1000.0
}

/// JavaScript's `String.prototype.trim` white space, enough for page names.
fn is_js_space(unit: u16) -> bool {
    matches!(
        unit,
        0x09..=0x0D | 0x20 | 0xA0 | 0x1680 | 0x2000..=0x200A | 0x2028 | 0x2029 | 0x202F | 0x205F
            | 0x3000 | 0xFEFF
    )
}

/// Where `text` starts and ends without JavaScript's `trim` white space at either end.
fn js_trim_range(text: &[u16]) -> (usize, usize) {
    let start = text
        .iter()
        .position(|u| !is_js_space(*u))
        .unwrap_or(text.len());
    let end = text
        .iter()
        .rposition(|u| !is_js_space(*u))
        .map_or(start, |e| e + 1);
    (start, end)
}

/// The page names of a garden, ready to search as Logseq does. Build it once per set of
/// names and reuse it for every keystroke.
#[derive(Debug, Clone, Default)]
pub struct PageSearch {
    entries: Vec<Option<Entry>>,
}

impl PageSearch {
    /// Index `names`. A name's number in every answer is its place in `names`, and its place
    /// in Logseq's index, which breaks ties, comes from [`index_place`]. Blank names are
    /// left out, as Logseq leaves them out.
    pub fn new<'a>(names: impl IntoIterator<Item = &'a str>) -> Self {
        let entries = names
            .into_iter()
            .map(|name| {
                if name.trim().is_empty() {
                    return None;
                }
                let normalized = search_normalize(name);
                let lower: Vec<u16> = String::from_utf16_lossy(&normalized)
                    .to_lowercase()
                    .encode_utf16()
                    .collect();
                let lower = (lower != normalized).then(|| lower.into_boxed_slice());
                let (start, end) = js_trim_range(&normalized);
                let norm = field_norm(&normalized);
                Some(Entry {
                    place: index_place(name),
                    normalized: normalized.into_boxed_slice(),
                    lower,
                    trimmed: (start as u32, end as u32),
                    norm,
                })
            })
            .collect();
        Self { entries }
    }

    /// How many names were given.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether no names were given.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The numbers of the names Logseq's `page-search` returns for `query`, in its order:
    /// Fuse.js's best `limit` by score, ties in Logseq's index order, one per normalized name, then
    /// only the names that hold the cleaned query's characters in order. `skip` leaves a
    /// name out of the index for this search alone.
    pub fn search(
        &self,
        query: &str,
        limit: usize,
        skip: impl Fn(usize) -> bool + Sync,
    ) -> Vec<usize> {
        let pattern = clean_query(query);
        if pattern.iter().all(|unit| is_js_space(*unit)) {
            return Vec::new();
        }
        if limit == 0 {
            return Vec::new();
        }
        self.search_parts(None, &pattern, limit, &skip)
    }

    /// [`Self::search`] over these names followed by `more`, numbered after them.
    pub fn search_with(
        &self,
        more: &PageSearch,
        query: &str,
        limit: usize,
        skip: impl Fn(usize) -> bool + Sync,
    ) -> Vec<usize> {
        let pattern = clean_query(query);
        if pattern.iter().all(|unit| is_js_space(*unit)) {
            return Vec::new();
        }
        self.search_parts(Some(more), &pattern, limit, &skip)
    }

    fn search_parts(
        &self,
        more: Option<&PageSearch>,
        pattern: &[u16],
        limit: usize,
        skip: &(impl Fn(usize) -> bool + Sync),
    ) -> Vec<usize> {
        let total = self.entries.len() + more.map_or(0, PageSearch::len);
        let pieces = std::thread::available_parallelism()
            .map_or(1, usize::from)
            .min(total / MIN_PIECE)
            .max(1);
        Parts { base: self, more }.search_in_pieces(pattern, limit, skip, pieces)
    }
}

/// A [`PageSearch`] and the names searched after it, numbered as one list.
#[derive(Clone, Copy)]
struct Parts<'a> {
    base: &'a PageSearch,
    more: Option<&'a PageSearch>,
}

impl<'a> Parts<'a> {
    fn len(&self) -> usize {
        self.base.entries.len() + self.more.map_or(0, PageSearch::len)
    }

    fn entry(&self, at: usize) -> Option<&'a Entry> {
        let base = self.base.entries.len();
        if at < base {
            self.base.entries[at].as_ref()
        } else {
            self.more?.entries.get(at - base)?.as_ref()
        }
    }

    /// [`Self::search`] for a cleaned query, over `pieces` parts of the index searched on
    /// threads of their own. Each part keeps its own best `limit`; the best `limit` of their
    /// union is the index's best `limit`, so the answer is the same for any number of parts.
    fn search_in_pieces(
        &self,
        pattern: &[u16],
        limit: usize,
        skip: &(impl Fn(usize) -> bool + Sync),
        pieces: usize,
    ) -> Vec<usize> {
        let searcher = Bitap::new(pattern);
        let bound = ScoreLowerBound::new(&searcher);
        let size = self.len().div_ceil(pieces);
        let search_piece = |offset: usize| {
            let end = (offset + size).min(self.len());
            self.best_in(offset..end, &searcher, bound.as_ref(), limit, skip)
        };
        let mut scored: Vec<Scored> = if pieces == 1 {
            search_piece(0)
        } else {
            std::thread::scope(|scope| {
                let workers: Vec<_> = (1..pieces)
                    .map(|piece| scope.spawn(move || search_piece(piece * size)))
                    .collect();
                let mut all = search_piece(0);
                for worker in workers {
                    all.extend(worker.join().expect("page search piece"));
                }
                all
            })
        };
        scored.sort_unstable();
        scored.truncate(limit);
        let scored: Vec<(f64, usize)> = scored.into_iter().map(|s| (s.score, s.at)).collect();

        // `exact-matched?` normalizes the cleaned query once more.
        let ordered = search_normalize(&String::from_utf16_lossy(pattern));
        let mut seen_names: BTreeSet<&[u16]> = BTreeSet::new();
        scored
            .into_iter()
            .filter_map(|(_, at)| {
                let entry = self.entry(at)?;
                seen_names.insert(entry.trimmed()).then_some(at)
            })
            .filter(|at| {
                let entry = self.entry(*at).expect("scored entry");
                in_order(&ordered, &entry.normalized)
            })
            .collect()
    }
    /// The best `limit` names among `range`, as Fuse.js would rank them.
    fn best_in(
        &self,
        range: std::ops::Range<usize>,
        searcher: &Bitap,
        bound: Option<&ScoreLowerBound>,
        limit: usize,
        skip: &impl Fn(usize) -> bool,
    ) -> Vec<Scored> {
        let mut scratch = Scratch::default();
        // The best so far, the worst on top.
        let mut best: BinaryHeap<Scored> = BinaryHeap::with_capacity(limit + 1);
        let mut score = |at: usize, entry: &Entry, best: &mut BinaryHeap<Scored>| {
            let Some(score) = searcher.search_in(entry.lower(), &mut scratch) else {
                return;
            };
            // One key of weight 1: the score raised to the field-length norm, with an exact
            // match counted as the smallest positive number.
            let base = if score == 0.0 { f64::EPSILON } else { score };
            let scored = Scored {
                score: base.powf(entry.norm),
                place: entry.place,
                at,
            };
            if best.len() < limit {
                best.push(scored);
            } else if scored < *best.peek().expect("full heap") {
                best.pop();
                best.push(scored);
            }
        };
        let Some(bound) = bound else {
            for at in range {
                if let Some(entry) = self.entry(at).filter(|_| !skip(at)) {
                    score(at, entry, &mut best);
                }
            }
            return best.into_vec();
        };
        // Names grouped by the fewest edits they need, then searched fewest first: the best
        // names fill the heap early, and a name whose bound cannot beat the worst kept score
        // is never searched. Its score is at least its bound, and a tie goes to the lower
        // place, so the answer is the same as searching every name.
        let mut groups: Vec<Vec<usize>> = vec![Vec::new(); bound.len as usize + 1];
        for at in range {
            let Some(entry) = self.entry(at).filter(|_| !skip(at)) else {
                continue;
            };
            let edits = bound.least_edits(entry.lower());
            if f64::from(edits) / bound.len > THRESHOLD {
                continue;
            }
            groups[edits as usize].push(at);
        }
        for (edits, group) in groups.iter().enumerate() {
            let least = edits as f64 / bound.len;
            for &at in group {
                let entry = self.entry(at).expect("grouped entry");
                if best.len() == limit {
                    let worst = best.peek().expect("full heap");
                    let lowest = least.powf(entry.norm);
                    if lowest > worst.score
                        || (lowest == worst.score && (entry.place, at) > (worst.place, worst.at))
                    {
                        continue;
                    }
                }
                score(at, entry, &mut best);
            }
        }
        best.into_vec()
    }
}

/// A name's final score and its place in the index, ordered as Fuse.js sorts results:
/// lower score first, then the earlier place in Logseq's index, then the lower number.
#[derive(Debug, Clone, Copy)]
struct Scored {
    score: f64,
    place: u32,
    at: usize,
}

impl PartialEq for Scored {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Scored {}
impl PartialOrd for Scored {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Scored {
    fn cmp(&self, other: &Self) -> Ordering {
        self.score
            .total_cmp(&other.score)
            .then(self.place.cmp(&other.place))
            .then(self.at.cmp(&other.at))
    }
}

/// A lower bound on Bitap's score for a name, found without running Bitap. Bitap reports a
/// score of at least `e / m`, where `m` is the query's length and `e` the fewest edits that
/// turn the query into part of the name. Two counts bound `e` from below: each query
/// character the name lacks needs an edit, and an edit spoils at most two of the query's
/// `m - 1` pairs of neighbouring characters, so `e` is at least half the pairs the name lacks
/// (the q-gram lemma). `None` for a query Fuse.js splits into pieces, whose scores average
/// differently.
struct ScoreLowerBound {
    slot: [u8; 128],
    other: Vec<(u16, u8)>,
    needed: Vec<u8>,
    /// For each pair of ASCII characters, the query positions where that pair starts.
    pairs: Box<[u32]>,
    /// The same for pairs with a character outside ASCII.
    other_pairs: Vec<((u16, u16), u32)>,
    pair_count: u32,
    len: f64,
}

impl ScoreLowerBound {
    fn new(searcher: &Bitap) -> Option<Self> {
        let [chunk] = searcher.chunks.as_slice() else {
            return None;
        };
        let mut slot = [u8::MAX; 128];
        let mut other: Vec<(u16, u8)> = Vec::new();
        let mut needed: Vec<u8> = Vec::new();
        for unit in &chunk.pattern {
            let known = if *unit < 128 {
                (slot[*unit as usize] != u8::MAX).then_some(slot[*unit as usize])
            } else {
                other.iter().find(|(u, _)| u == unit).map(|(_, s)| *s)
            };
            match known {
                Some(at) => needed[at as usize] += 1,
                None => {
                    let at = needed.len() as u8;
                    needed.push(1);
                    if *unit < 128 {
                        slot[*unit as usize] = at;
                    } else {
                        other.push((*unit, at));
                    }
                }
            }
        }
        let mut pairs = vec![0u32; 128 * 128].into_boxed_slice();
        let mut other_pairs: Vec<((u16, u16), u32)> = Vec::new();
        for (at, pair) in chunk.pattern.windows(2).enumerate() {
            let bit = 1u32 << at;
            if pair[0] < 128 && pair[1] < 128 {
                pairs[usize::from(pair[0]) * 128 + usize::from(pair[1])] |= bit;
            } else if let Some(entry) = other_pairs
                .iter_mut()
                .find(|(p, _)| *p == (pair[0], pair[1]))
            {
                entry.1 |= bit;
            } else {
                other_pairs.push(((pair[0], pair[1]), bit));
            }
        }
        Some(Self {
            slot,
            other,
            needed,
            pairs,
            other_pairs,
            pair_count: chunk.pattern.len().saturating_sub(1) as u32,
            len: chunk.pattern.len() as f64,
        })
    }

    /// The fewest edits that turn the query into part of `text`, or fewer.
    fn least_edits(&self, text: &[u16]) -> u32 {
        self.missing_characters(text)
            .max(self.missing_pairs(text).div_ceil(2))
    }

    /// Half the query's pairs the name lacks, rounded up, bounds the edits from below.
    fn missing_pairs(&self, text: &[u16]) -> u32 {
        let mut found = 0u32;
        for pair in text.windows(2) {
            found |= if pair[0] < 128 && pair[1] < 128 {
                self.pairs[usize::from(pair[0]) * 128 + usize::from(pair[1])]
            } else {
                self.other_pairs
                    .iter()
                    .find(|(p, _)| *p == (pair[0], pair[1]))
                    .map_or(0, |(_, bits)| *bits)
            };
        }
        self.pair_count - found.count_ones()
    }

    fn missing_characters(&self, text: &[u16]) -> u32 {
        let mut missing = [0u8; MAX_BITS];
        missing[..self.needed.len()].copy_from_slice(&self.needed);
        for unit in text {
            let at = if *unit < 128 {
                self.slot[*unit as usize]
            } else {
                self.other
                    .iter()
                    .find(|(u, _)| u == unit)
                    .map_or(u8::MAX, |(_, s)| *s)
            };
            if at != u8::MAX {
                let count = &mut missing[at as usize];
                *count = count.saturating_sub(1);
            }
        }
        missing.iter().map(|n| u32::from(*n)).sum()
    }
}

/// Bitap's two rows, kept between names so a search allocates them once.
#[derive(Default)]
struct Scratch {
    bits: Vec<u32>,
    last: Vec<u32>,
}

/// Logseq's `exact-matched?`: the query's code units appear in order in the name.
fn in_order(query: &[u16], name: &[u16]) -> bool {
    let mut rest = name.iter();
    query
        .iter()
        .all(|unit| rest.any(|candidate| candidate == unit))
}

/// Fuse.js's Bitap searcher for one lower-case pattern, split into pieces of at most
/// [`MAX_BITS`] code units.
struct Bitap {
    pattern: Vec<u16>,
    chunks: Vec<Chunk>,
}

struct Chunk {
    pattern: Vec<u16>,
    ascii: [u32; 128],
    other: Vec<(u16, u32)>,
    start: usize,
}

impl Chunk {
    fn new(pattern: &[u16], start: usize) -> Self {
        let mut ascii = [0u32; 128];
        let mut other: Vec<(u16, u32)> = Vec::new();
        let len = pattern.len();
        for (i, unit) in pattern.iter().enumerate() {
            let bit = 1u32 << (len - i - 1);
            if *unit < 128 {
                ascii[*unit as usize] |= bit;
            } else if let Some(entry) = other.iter_mut().find(|(u, _)| u == unit) {
                entry.1 |= bit;
            } else {
                other.push((*unit, bit));
            }
        }
        Self {
            pattern: pattern.to_vec(),
            ascii,
            other,
            start,
        }
    }

    fn mask(&self, unit: u16) -> u32 {
        if unit < 128 {
            self.ascii[unit as usize]
        } else {
            self.other
                .iter()
                .find(|(u, _)| *u == unit)
                .map_or(0, |(_, bit)| *bit)
        }
    }
}

impl Bitap {
    fn new(pattern: &[u16]) -> Self {
        let lower: Vec<u16> = String::from_utf16_lossy(pattern)
            .to_lowercase()
            .encode_utf16()
            .collect();
        let len = lower.len();
        let mut chunks = Vec::new();
        if len > MAX_BITS {
            let remainder = len % MAX_BITS;
            let end = len - remainder;
            let mut i = 0;
            while i < end {
                chunks.push(Chunk::new(&lower[i..i + MAX_BITS], i));
                i += MAX_BITS;
            }
            if remainder > 0 {
                let start = len - MAX_BITS;
                chunks.push(Chunk::new(&lower[start..], start));
            }
        } else if len > 0 {
            chunks.push(Chunk::new(&lower, 0));
        }
        Self {
            pattern: lower,
            chunks,
        }
    }

    /// `BitapSearch.searchIn`: `None` when the text does not match, else its score, 0 for
    /// the same text.
    fn search_in(&self, text: &[u16], scratch: &mut Scratch) -> Option<f64> {
        if self.pattern == text {
            return Some(0.0);
        }
        let mut total = 0.0;
        let mut matched = false;
        for chunk in &self.chunks {
            let (is_match, score) = bitap(text, chunk, scratch);
            matched |= is_match;
            total += score;
        }
        matched.then(|| total / self.chunks.len() as f64)
    }
}

fn compute_score(errors: usize, pattern_len: usize, current: i64, expected: i64) -> f64 {
    let accuracy = errors as f64 / pattern_len as f64;
    let proximity = (expected - current).abs() as f64;
    accuracy + proximity / DISTANCE
}

/// The first place at or after `from` where `pattern` occurs in `text`.
fn index_of(text: &[u16], pattern: &[u16], from: usize) -> Option<usize> {
    if from > text.len() || pattern.len() > text.len() - from {
        return None;
    }
    text[from..]
        .windows(pattern.len())
        .position(|window| window == pattern)
        .map(|at| at + from)
}

/// Fuse.js 6.4.6's `search` (`src/search/bitap/search.js`) with Logseq's options, step for
/// step, including the score it reports: the last one computed, at least 0.001.
fn bitap(text: &[u16], chunk: &Chunk, scratch: &mut Scratch) -> (bool, f64) {
    let pattern = &chunk.pattern;
    let pattern_len = pattern.len();
    let text_len = text.len();
    let expected = chunk.start.min(text_len) as i64;
    let mut threshold = THRESHOLD;
    let mut best_location = expected;

    while let Some(index) = index_of(text, pattern, best_location as usize) {
        let score = compute_score(0, pattern_len, index as i64, expected);
        threshold = threshold.min(score);
        best_location = (index + pattern_len) as i64;
    }

    best_location = -1;
    let Scratch { bits, last } = scratch;
    // The previous row starts empty: every entry reads as 0, as an unset JavaScript array
    // entry does in a bitwise operation.
    last.clear();
    let mut final_score = 1.0;
    let mut bin_max = (pattern_len + text_len) as i64;
    let mask = 1u32 << (pattern_len - 1);

    for i in 0..pattern_len {
        let mut bin_min = 0i64;
        let mut bin_mid = bin_max;
        while bin_min < bin_mid {
            let score = compute_score(i, pattern_len, expected + bin_mid, expected);
            if score <= threshold {
                bin_min = bin_mid;
            } else {
                bin_max = bin_mid;
            }
            bin_mid = (bin_max - bin_min) / 2 + bin_min;
        }
        bin_max = bin_mid;

        let mut start = (expected - bin_mid + 1).max(1);
        let finish = ((expected + bin_mid).min(text_len as i64) + pattern_len as i64) as usize;
        bits.clear();
        bits.resize(finish + 2, 0);
        bits[finish + 1] = (1u32 << i).wrapping_sub(1);
        let previous = |at: usize| last.get(at).copied().unwrap_or(0);

        let mut j = finish as i64;
        while j >= start {
            let ju = j as usize;
            let current = j - 1;
            let char_match = text
                .get(current as usize)
                .map_or(0, |unit| chunk.mask(*unit));
            bits[ju] = ((bits[ju + 1] << 1) | 1) & char_match;
            if i > 0 {
                bits[ju] |= ((previous(ju + 1) | previous(ju)) << 1) | 1 | previous(ju + 1);
            }
            if bits[ju] & mask != 0 {
                final_score = compute_score(i, pattern_len, current, expected);
                if final_score <= threshold {
                    threshold = final_score;
                    best_location = current;
                    if best_location <= expected {
                        break;
                    }
                    start = (2 * expected - best_location).max(1);
                }
            }
            j -= 1;
        }

        let score = compute_score(i + 1, pattern_len, expected, expected);
        if score > threshold {
            break;
        }
        std::mem::swap(bits, last);
    }
    (best_location >= 0, final_score.max(0.001))
}

/// Logseq's `page-name-sanity-lc`, which names a page: lower case without one leading and
/// one trailing `/`, in NFC.
pub fn page_name_key(text: &str) -> String {
    let lower = text.to_lowercase();
    let trimmed = lower.strip_prefix('/').unwrap_or(&lower);
    let trimmed = trimmed.strip_suffix('/').unwrap_or(trimmed);
    trimmed.nfc().collect()
}

/// Google Closure's `caseInsensitiveStartsWith`, which compares the name's first code units
/// with the typed text in lower case.
fn starts_with_ignoring_case(name: &[u16], typed_lower: &str, typed_len: usize) -> bool {
    let head = &name[..typed_len.min(name.len())];
    String::from_utf16_lossy(head).to_lowercase() == typed_lower
}

/// The `[[` and `#` menus' order for the names [`PageSearch::search`] found: when one name
/// is the typed text, every name shortest first; otherwise the names that start with the
/// typed text first, each group shortest first; ties in UTF-16 code unit order. Blank typed
/// text lists nothing. Logseq's menu also lists the typed text as a row of its own;
/// [`typed_row_place`] says where.
pub fn menu_order<'a>(
    found: Vec<usize>,
    name: impl Fn(usize) -> &'a str,
    typed: &str,
) -> Vec<usize> {
    if typed.trim().is_empty() {
        return Vec::new();
    }
    let typed_key = page_name_key(typed.trim());
    let units = |at: usize| -> Vec<u16> { name(at).trim().encode_utf16().collect() };
    let mut keyed: Vec<(bool, usize, Vec<u16>, usize)> = Vec::with_capacity(found.len());
    let exact = found.iter().any(|at| page_name_key(name(*at)) == typed_key);
    let typed_lower = typed.to_lowercase();
    let typed_len = typed.encode_utf16().count();
    for at in found {
        let text = units(at);
        let later = !exact && !starts_with_ignoring_case(&text, &typed_lower, typed_len);
        keyed.push((later, text.len(), text, at));
    }
    keyed.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then(a.1.cmp(&b.1))
            .then_with(|| a.2.cmp(&b.2))
    });
    keyed.into_iter().map(|(_, _, _, at)| at).collect()
}

/// Where the `[[` and `#` menus list the typed text itself among the names [`menu_order`]
/// gave, or `None` when they leave it out: when the typed text is blank, or when one of the
/// names is the typed text. Otherwise the row comes first, or second when the first name
/// starts with the typed text ([`page-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L105-L148)).
/// The search can leave out a page whose name is the typed text, such as `19/9/4`, whose
/// cleaned query `1994` other names match better, or `)`, whose cleaned query is empty.
/// The row then shows that page, as Logseq labels it `New page` only when no page has the
/// name.
pub fn typed_row_place<'a>(
    ordered: &[usize],
    name: impl Fn(usize) -> &'a str,
    typed: &str,
) -> Option<usize> {
    if typed.trim().is_empty() {
        return None;
    }
    let typed_key = page_name_key(typed.trim());
    if ordered
        .iter()
        .any(|at| page_name_key(name(*at)) == typed_key)
    {
        return None;
    }
    let first_starts = ordered.first().is_some_and(|at| {
        let text: Vec<u16> = name(*at).trim().encode_utf16().collect();
        starts_with_ignoring_case(&text, &typed.to_lowercase(), typed.encode_utf16().count())
    });
    Some(usize::from(first_starts))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(names: &[&str], query: &str) -> Vec<String> {
        let search = PageSearch::new(names.iter().copied());
        search
            .search(query, LIMIT, |_| false)
            .into_iter()
            .map(|at| names[at].to_owned())
            .collect()
    }

    #[test]
    fn keeps_names_that_hold_the_query_in_order() {
        let names = ["Blog", "Log", "Logbook", "Glow"];
        let result = found(&names, "log");
        assert!(result.contains(&"Blog".to_owned()));
        assert!(!result.contains(&"Glow".to_owned()), "{result:?}");
        assert_eq!(result[0], "Log");
    }

    #[test]
    fn the_menu_lists_the_typed_text_unless_a_name_is_the_typed_text() {
        let names = ["Logbook", "Blog", "Log", "Catalog"];
        let at = |at: usize| names[at];
        // Blank text, or a name that is the typed text: no row.
        assert_eq!(typed_row_place(&[0], at, "  "), None);
        assert_eq!(typed_row_place(&[2, 1], at, "LOG"), None);
        // Nothing found: the row alone.
        assert_eq!(typed_row_place(&[], at, ")"), Some(0));
        // The first name starts with the typed text: the row comes second.
        assert_eq!(typed_row_place(&[0, 1], at, "logb"), Some(1));
        // Otherwise the row comes first.
        assert_eq!(typed_row_place(&[1, 3], at, "og"), Some(0));
    }

    #[test]
    fn the_menu_puts_the_shortest_names_first_after_an_exact_name() {
        let names = ["Logbook", "Blog", "Log"];
        let search = PageSearch::new(names);
        let menu = menu_order(
            search.search("log", LIMIT, |_| false),
            |at| names[at],
            "log",
        );
        let menu: Vec<_> = menu.into_iter().map(|at| names[at]).collect();
        assert_eq!(menu, ["Log", "Blog", "Logbook"]);
    }

    #[test]
    fn the_menu_puts_names_that_start_with_the_typed_text_first() {
        let names = [
            "mise/Q/If I place an executable file task in ~",
            "mise File Task Groups",
            "mise File Tasks",
        ];
        let search = PageSearch::new(names);
        let typed = "mise file task";
        let menu = menu_order(
            search.search(typed, LIMIT, |_| false),
            |at| names[at],
            typed,
        );
        let menu: Vec<_> = menu.into_iter().map(|at| names[at]).collect();
        assert_eq!(menu, [names[2], names[1], names[0]]);
    }

    #[test]
    fn a_trailing_slash_names_the_namespace_page() {
        let names = ["Fruit/Apple", "Fruit", "Fruit/Pear"];
        let search = PageSearch::new(names);
        let menu = menu_order(
            search.search("Fruit/", LIMIT, |_| false),
            |at| names[at],
            "Fruit/",
        );
        let menu: Vec<_> = menu.into_iter().map(|at| names[at]).collect();
        assert_eq!(menu, ["Fruit", "Fruit/Pear", "Fruit/Apple"]);
    }

    #[test]
    fn accents_and_letter_case_are_ignored() {
        assert_eq!(found(&["Café Crème"], "cafe creme"), ["Café Crème"]);
        assert_eq!(found(&["café"], "CAFÉ"), ["café"]);
    }

    #[test]
    fn blank_typed_text_finds_nothing() {
        assert!(found(&["Log"], "  ").is_empty());
        assert!(menu_order(vec![0], |_| "Log", " ").is_empty());
    }

    #[test]
    fn threads_give_the_same_answer_as_one() {
        let names_text = include_str!("../../../tests/page-search/names.txt");
        let names: Vec<&str> = names_text.lines().collect();
        let search = PageSearch::new(names.iter().copied());
        for query in [
            "m",
            "log",
            "mise file task",
            "fruit/",
            "an extremely long page name that goes past",
        ] {
            let pattern = clean_query(query);
            let parts = Parts {
                base: &search,
                more: None,
            };
            let one = parts.search_in_pieces(&pattern, LIMIT, &|_| false, 1);
            for pieces in [2, 3, 7, 16] {
                let many = parts.search_in_pieces(&pattern, LIMIT, &|_| false, pieces);
                assert_eq!(one, many, "{query:?} in {pieces} pieces");
            }
        }
    }

    #[test]
    fn hashes_as_clojurescript_does() {
        // Values from the JavaScript port of ClojureScript 1.11's hash functions.
        assert_eq!(string_hash("foo"), 493_551_392);
        assert_eq!(vector_hash("foo"), -1_318_602_036);
    }

    #[test]
    fn a_long_query_is_searched_in_pieces() {
        let long = "an extremely long page name that goes past thirty two characters";
        assert_eq!(found(&[long, "short"], long), [long]);
    }
}
