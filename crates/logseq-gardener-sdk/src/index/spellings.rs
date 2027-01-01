//! A document's spelling of each page name, kept compactly.
//!
//! Every indexed document keeps two maps from a page's [`super::reference_key`] to how the
//! document spells it. Most documents name a few pages, and a `BTreeMap<String, String>`
//! allocates a tree node with room for many entries even for one, plus two strings for each
//! entry, so in a large garden the two maps took more heap than the pages' text. [`Spellings`] keeps every key and
//! spelling of a document in one string and their ends in one list, and keeps a spelling
//! that equals its key only once.

use std::collections::BTreeMap;
use std::fmt;

/// Set on an entry's spelling end when the spelling is the key itself.
const SAME_AS_KEY: u32 = 1 << 31;

/// A map from page key to spelling, sorted by key, in two allocations.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Spellings {
    /// Each key followed by its spelling, unless the spelling is the key.
    text: Box<str>,
    /// For each entry, the end of its key and the end of its spelling in `text`, with
    /// [`SAME_AS_KEY`] set on the spelling end when the entry keeps no spelling of its own.
    ends: Box<[(u32, u32)]>,
}

impl Spellings {
    /// The spelling of `key`.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.position(key).map(|at| self.entry(at).1)
    }

    /// Whether the map holds `key`.
    pub fn contains_key(&self, key: &str) -> bool {
        self.position(key).is_some()
    }

    /// The keys, in order.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        (0..self.ends.len()).map(|at| self.entry(at).0)
    }

    /// The keys and their spellings, in key order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        (0..self.ends.len()).map(|at| self.entry(at))
    }

    /// How many keys the map holds.
    pub fn len(&self) -> usize {
        self.ends.len()
    }

    /// Whether the map holds no key.
    pub fn is_empty(&self) -> bool {
        self.ends.is_empty()
    }

    fn position(&self, key: &str) -> Option<usize> {
        let mut low = 0;
        let mut high = self.ends.len();
        while low < high {
            let middle = (low + high) / 2;
            match self.entry(middle).0.cmp(key) {
                std::cmp::Ordering::Less => low = middle + 1,
                std::cmp::Ordering::Greater => high = middle,
                std::cmp::Ordering::Equal => return Some(middle),
            }
        }
        None
    }

    fn entry(&self, at: usize) -> (&str, &str) {
        let start = match at {
            0 => 0,
            _ => (self.ends[at - 1].1 & !SAME_AS_KEY) as usize,
        };
        let (key_end, spelling_end) = self.ends[at];
        let key = &self.text[start..key_end as usize];
        if spelling_end & SAME_AS_KEY != 0 {
            (key, key)
        } else {
            (key, &self.text[key_end as usize..spelling_end as usize])
        }
    }
}

impl From<BTreeMap<String, String>> for Spellings {
    fn from(map: BTreeMap<String, String>) -> Self {
        let mut text = String::with_capacity(
            map.iter()
                .map(|(key, spelling)| key.len() + if key == spelling { 0 } else { spelling.len() })
                .sum(),
        );
        let mut ends = Vec::with_capacity(map.len());
        for (key, spelling) in &map {
            text.push_str(key);
            let key_end = text.len();
            let spelling_end = if key == spelling {
                key_end | SAME_AS_KEY as usize
            } else {
                text.push_str(spelling);
                text.len()
            };
            let fits = |end: usize| u32::try_from(end).ok().filter(|end| end & SAME_AS_KEY == 0);
            let (Some(key_end), Some(_)) = (fits(key_end), fits(text.len())) else {
                panic!("a document's page names take more than 2 GiB");
            };
            ends.push((key_end, spelling_end as u32));
        }
        Spellings {
            text: text.into_boxed_str(),
            ends: ends.into_boxed_slice(),
        }
    }
}

impl FromIterator<(String, String)> for Spellings {
    fn from_iter<I: IntoIterator<Item = (String, String)>>(entries: I) -> Self {
        entries.into_iter().collect::<BTreeMap<_, _>>().into()
    }
}

impl fmt::Debug for Spellings {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_map().entries(self.iter()).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::Spellings;
    use std::collections::BTreeMap;

    #[test]
    fn keeps_every_key_and_spelling_in_order() {
        let map: BTreeMap<String, String> = [
            ("logseq", "Logseq"),
            ("a/b", "a/b"),
            ("zed", "Zed"),
            ("é", "É"),
            ("same", "same"),
        ]
        .into_iter()
        .map(|(key, spelling)| (key.to_owned(), spelling.to_owned()))
        .collect();
        let spellings = Spellings::from(map.clone());
        assert_eq!(spellings.len(), map.len());
        assert!(
            spellings.iter().eq(map
                .iter()
                .map(|(key, spelling)| (key.as_str(), spelling.as_str())))
        );
        for (key, spelling) in &map {
            assert_eq!(spellings.get(key), Some(spelling.as_str()));
            assert!(spellings.contains_key(key));
        }
        assert_eq!(spellings.get("missing"), None);
        assert_eq!(spellings.get(""), None);
        assert!(spellings.keys().eq(map.keys().map(String::as_str)));
    }

    #[test]
    fn an_empty_map_finds_nothing() {
        let spellings = Spellings::default();
        assert!(spellings.is_empty());
        assert_eq!(spellings.get("a"), None);
        assert_eq!(Spellings::from(BTreeMap::new()), spellings);
    }
}
