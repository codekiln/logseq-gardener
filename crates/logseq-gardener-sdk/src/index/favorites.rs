//! The garden's favorite pages, the `:favorites` setting of `logseq/config.edn`, as the
//! Favorites section of Logseq 0.10.15's left sidebar lists them, and the edit that adds or
//! removes a page, as Logseq's `mod+shift+f` does.

use std::collections::BTreeSet;

use super::namespace_place::PlacedPage;
use super::rename::Replacement;
use super::{GardenIndex, PageId, SourceRange};
use crate::garden_config::{self, FavoritesValue};
use crate::page_names::{built_in_page_title, lookup_key, reference_key};

/// Whether an edit adds the page to the favorites or removes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FavoriteChange {
    Added,
    Removed,
}

/// The edit of `logseq/config.edn` that adds a page to `:favorites` or removes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FavoriteEdit {
    pub change: FavoriteChange,
    /// Replacements in the text of `logseq/config.edn`, in order and not overlapping.
    pub replacements: Vec<Replacement>,
}

/// Why `logseq/config.edn` cannot take a favorite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FavoriteRefusal {
    Unreadable,
    NoName,
}

impl std::fmt::Display for FavoriteRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Unreadable => "logseq/config.edn does not read as one EDN map",
            Self::NoName => "the page has no name",
        })
    }
}

impl GardenIndex {
    /// The favorites of `config`, the text of `logseq/config.edn`, as Logseq 0.10.15's left
    /// sidebar lists them: the strings of the vector in their order, each name once without
    /// regard to letter case, and only a name that names a page. A page here is one Logseq keeps without a
    /// file too: a name that a link, tag or property value writes, a namespace parent, a
    /// property key and a page Logseq creates in every graph, such as `Contents`
    /// ([`favorites` in Logseq 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/container.cljs#L202-L227)).
    /// An alias lists under its own spelling and leads to the page it names.
    pub fn favorites(&self, config: &str) -> Vec<PlacedPage> {
        let entries = garden_config::favorites_layout(config)
            .and_then(|layout| layout.value)
            .map(|value| value.entries)
            .unwrap_or_default();
        let mut seen = BTreeSet::new();
        let mut found = Vec::new();
        for entry in &entries {
            let name = entry.name.trim();
            let key = lookup_key(name);
            if name.is_empty() || !seen.insert(key.clone()) {
                continue;
            }
            match self.page_id(name) {
                PageId::Document(path) => {
                    let Some(document) = self.documents.get(&path) else {
                        continue;
                    };
                    let title = document.title.clone().unwrap_or_else(|| name.to_owned());
                    // An alias, as the page's `alias::` spells it.
                    let spelling = if lookup_key(&title) == key {
                        title
                    } else {
                        document
                            .page_spellings
                            .get(&reference_key(name))
                            .cloned()
                            .unwrap_or_else(|| name.to_owned())
                    };
                    found.push(PlacedPage {
                        name: spelling,
                        path,
                        exists: true,
                    });
                }
                PageId::Name(_) | PageId::Journal(_) | PageId::Ambiguous(_) => {
                    if let Some(title) = built_in_page_title(name) {
                        found.push(self.placed(title));
                    } else if self.has_page_without_file(&key) || self.is_property_key(&key) {
                        found.push(self.placed(name));
                    }
                }
            }
        }
        found
    }

    /// Whether a page writes `key`, a lookup key, as a property key, for which Logseq keeps a
    /// page.
    fn is_property_key(&self, key: &str) -> bool {
        self.documents.values().any(|document| {
            document
                .property_names
                .iter()
                .any(|name| lookup_key(name) == key)
        })
    }
}

/// The edit of `config`, the text of `logseq/config.edn`, that adds `name` to `:favorites`
/// or removes it, as Logseq 0.10.15's `toggle-favorite!` does
/// ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L312-L350)).
///
/// When an entry equals `name` without regard to letter case, the edit removes every such
/// entry. Otherwise it puts `name` first in the vector, where Logseq's `favorite-page!` puts
/// it, and writes `:favorites ["name"]` at the end of the map when the setting is missing or
/// is not a vector. The rest of the file keeps its text, comments included.
pub fn favorite_edit(config: &str, name: &str) -> Result<FavoriteEdit, FavoriteRefusal> {
    let name = name.trim();
    if name.is_empty() {
        return Err(FavoriteRefusal::NoName);
    }
    let layout = garden_config::favorites_layout(config).ok_or(FavoriteRefusal::Unreadable)?;
    let folded = name.to_lowercase();
    let literal = edn_string(name);
    let replacements = match &layout.value {
        Some(value) if value.vector => {
            let matching: Vec<usize> = value
                .entries
                .iter()
                .enumerate()
                .filter(|(_, entry)| entry.name.to_lowercase() == folded)
                .map(|(at, _)| at)
                .collect();
            if !matching.is_empty() {
                return Ok(FavoriteEdit {
                    change: FavoriteChange::Removed,
                    replacements: removals(config, value, &matching),
                });
            }
            let open = value.start + 1;
            let empty = config[open..value.end - 1].trim().is_empty();
            let text = if empty {
                literal
            } else {
                format!("{literal} ")
            };
            let range = if empty {
                SourceRange::new(open, value.end - 1)
            } else {
                SourceRange::new(open, open)
            };
            vec![Replacement { range, text }]
        }
        Some(value) => vec![Replacement {
            range: SourceRange::new(value.start, value.end),
            text: format!("[{literal}]"),
        }],
        None => {
            let before = config[..layout.map_end].trim_end();
            let opens_map = before.ends_with('{');
            let text = if opens_map {
                format!(":favorites [{literal}]")
            } else {
                format!("\n :favorites [{literal}]")
            };
            let at = before.len();
            vec![Replacement {
                range: SourceRange::new(at, at),
                text,
            }]
        }
    };
    Ok(FavoriteEdit {
        change: FavoriteChange::Added,
        replacements,
    })
}

/// The replacements that take the entries at `matching` out of the vector, each with the
/// space that separates it from what comes before it, or from what comes after it when it
/// is the vector's first item.
fn removals(config: &str, value: &FavoritesValue, matching: &[usize]) -> Vec<Replacement> {
    let open = value.start + 1;
    let close = value.end - 1;
    let mut replacements: Vec<Replacement> = Vec::new();
    let mut done = open;
    for &at in matching {
        let entry = &value.entries[at];
        let before = config[..entry.start].trim_end().len();
        let range = if before > open {
            SourceRange::new(before.max(done), entry.end)
        } else {
            let rest = &config[entry.end..close];
            SourceRange::new(
                entry.start,
                entry.end + (rest.len() - rest.trim_start().len()),
            )
        };
        done = range.end;
        replacements.push(Replacement {
            range,
            text: String::new(),
        });
    }
    replacements
}

/// An EDN string literal.
fn edn_string(text: &str) -> String {
    let mut literal = String::with_capacity(text.len() + 2);
    literal.push('"');
    for c in text.chars() {
        if matches!(c, '"' | '\\') {
            literal.push('\\');
        }
        literal.push(c);
    }
    literal.push('"');
    literal
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply(text: &str, edit: &FavoriteEdit) -> String {
        let mut out = text.to_owned();
        for replacement in edit.replacements.iter().rev() {
            out.replace_range(
                replacement.range.start..replacement.range.end,
                &replacement.text,
            );
        }
        out
    }

    fn toggled(text: &str, name: &str) -> (FavoriteChange, String) {
        let edit = favorite_edit(text, name).unwrap();
        (edit.change, apply(text, &edit))
    }

    #[test]
    fn adds_a_page_first_in_the_vector_as_logseq_does() {
        assert_eq!(
            toggled("{:favorites [\"Pie\" \"Fruit\"]}\n", "Apple"),
            (
                FavoriteChange::Added,
                "{:favorites [\"Apple\" \"Pie\" \"Fruit\"]}\n".to_owned()
            )
        );
        assert_eq!(
            toggled("{:favorites []}", "Apple").1,
            "{:favorites [\"Apple\"]}"
        );
        assert_eq!(
            toggled("{:favorites [ ]}", "say \"hi\"").1,
            "{:favorites [\"say \\\"hi\\\"\"]}"
        );
        assert_eq!(
            toggled("{:favorites [:kw]}", "Apple").1,
            "{:favorites [\"Apple\" :kw]}"
        );
    }

    #[test]
    fn adds_the_setting_when_it_is_missing_or_not_a_vector() {
        assert_eq!(
            toggled(";; config\n{:a 1\n :b 2 ; last\n}\n", "Apple").1,
            ";; config\n{:a 1\n :b 2 ; last\n :favorites [\"Apple\"]\n}\n"
        );
        assert_eq!(toggled("{}", "Apple").1, "{:favorites [\"Apple\"]}");
        assert_eq!(
            toggled("{:favorites nil :b 2}", "Apple").1,
            "{:favorites [\"Apple\"] :b 2}"
        );
    }

    #[test]
    fn removes_every_entry_that_names_the_page_in_any_case() {
        assert_eq!(
            toggled("{:favorites [\"apple\" \"Pie\" \"APPLE\"]}", "Apple"),
            (FavoriteChange::Removed, "{:favorites [\"Pie\"]}".to_owned())
        );
        assert_eq!(
            toggled(
                "{:favorites [\"Pie\"\n              \"Apple\"\n              \"Fruit\"]}",
                "apple"
            )
            .1,
            "{:favorites [\"Pie\"\n              \"Fruit\"]}"
        );
        assert_eq!(
            toggled("{:favorites [\"Apple\"]}", "Apple").1,
            "{:favorites []}"
        );
        assert_eq!(
            toggled("{:favorites [\"Apple\" \"Apple\"]}", "Apple").1,
            "{:favorites []}"
        );
    }

    #[test]
    fn keeps_other_forms_between_the_entries() {
        assert_eq!(
            toggled("{:favorites [\"Apple\" :kw \"apple\" \"Pie\"]}", "Apple").1,
            "{:favorites [:kw \"Pie\"]}"
        );
    }

    #[test]
    fn refuses_text_that_is_not_one_map_and_an_empty_name() {
        assert_eq!(
            favorite_edit("{:favorites [", "Apple"),
            Err(FavoriteRefusal::Unreadable)
        );
        assert_eq!(favorite_edit("{}", "  "), Err(FavoriteRefusal::NoName));
    }
}
