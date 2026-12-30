//! Flashcard decks as an editor reviews them: each `{{cards}}` deck with its due and total
//! counts, and a deck's due cards with the text a review shows. The cards, decks and due rule
//! are the SDK's ([`crate::cards`]), evaluated over the same query index as `{{query}}`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::block_tree;
use super::completion::{block_text, is_property_line};
use super::queries::{QueryFailure, QueryIndex, page_of};
use super::task_markers::block_at;
use super::{GardenIndex, PageId};
use crate::card_schedule::SrsSettings;
use crate::cards::{self, Card, Schedule};
use crate::garden::GardenDocument;
use crate::journals::JournalDate;
use crate::query::QueryGraph;
use crate::references::ReferenceIndex;

/// A `{{cards}}` block: its deck query, where its bullet starts and its first line without
/// the dash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeckBlock {
    pub query: String,
    pub block_start: usize,
    pub first_line: String,
}

/// `All`, the deck of every card, as Logseq's `Switch to` menu names it.
pub const ALL_CARDS: &str = "All";

/// One deck and its counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeckCount {
    /// The deck's query as its `{{cards}}` macro writes it, or [`ALL_CARDS`].
    pub query: String,
    pub due: usize,
    pub total: usize,
}

/// One card as a review shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct ReviewCard {
    /// The card's file, relative to the garden root.
    pub path: PathBuf,
    /// The start of the card's bullet line.
    pub block_start: usize,
    /// The bullet's first line without its dash, which finds the card again when it is scored.
    pub first_line: String,
    /// The page title, then the first line of each parent block, outermost first.
    pub breadcrumb: Vec<String>,
    /// The block's text without the card tag and without property lines.
    pub front: String,
    /// The children's text, without property lines, indented from the card's level.
    pub back: String,
    /// Whether the front or the back holds `{{cloze …}}`.
    pub cloze: bool,
    pub schedule: Schedule,
}

/// A deck's due cards, in Logseq's order, and what the review says when none is due.
#[derive(Debug, Clone, PartialEq)]
pub struct DeckReview {
    pub total: usize,
    pub cards: Vec<ReviewCard>,
    /// The earliest `card-next-schedule` among the deck's cards that are not due.
    pub next_due: Option<String>,
}

impl GardenIndex {
    /// Logseq's flashcard settings from `logseq/config.edn`.
    pub fn srs_settings(&self) -> SrsSettings {
        self.settings.srs
    }

    /// Every `{{cards}}` deck of the garden, each query once in the order the documents
    /// write them, then [`ALL_CARDS`], each with its due and total counts at `now` (Unix
    /// seconds). A deck whose query does not read counts no cards.
    pub fn card_decks(
        &self,
        queries: &mut QueryIndex,
        today: JournalDate,
        now: i64,
    ) -> Vec<DeckCount> {
        let mut seen = Vec::new();
        let arguments = self.documents.values().flat_map(|d| &d.deck_arguments);
        for argument in arguments {
            let argument = argument.trim().to_owned();
            if !argument.is_empty() && !seen.contains(&argument) {
                seen.push(argument);
            }
        }
        self.with_cards(queries, today, |graph, _, found| {
            let mut decks: Vec<DeckCount> = seen
                .iter()
                .map(|argument| {
                    let deck = cards::deck(
                        cards::deck_query(argument).as_deref(),
                        found,
                        graph,
                        today,
                        self.journal_formats(),
                        now,
                    )
                    .unwrap_or_default();
                    DeckCount {
                        query: argument.clone(),
                        due: deck.due.len(),
                        total: deck.total(),
                    }
                })
                .collect();
            decks.push(DeckCount {
                query: ALL_CARDS.to_owned(),
                due: found
                    .iter()
                    .filter(|card| card.schedule.is_due(now))
                    .count(),
                total: found.len(),
            });
            decks
        })
    }

    /// The deck of the `{{cards}}` block at `offset` in the page `path`: the query of the
    /// first `{{cards}}` macro in the own lines of the deepest block there, written as
    /// [`Self::card_decks`] writes it, or [`ALL_CARDS`] for a macro with no query. `None` when
    /// the page is not in the garden, the offset is in no block, or the block has no
    /// `{{cards}}` macro of its own. Logseq opens a deck's review from a click on its
    /// `{{cards}}` block
    /// ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L697-L700)).
    pub fn deck_at(&self, path: &Path, offset: usize) -> Option<String> {
        self.deck_block_at(path, offset).map(|deck| deck.query)
    }

    /// The `{{cards}}` block at `offset` in the page `path`, as [`Self::deck_at`] finds it,
    /// with where its bullet starts and its first line, the address a review summary is
    /// written under.
    pub fn deck_block_at(&self, path: &Path, offset: usize) -> Option<DeckBlock> {
        let source = self.documents.get(path)?.source();
        let tree = block_tree(source);
        let block = block_at(&tree.blocks, offset)?;
        let own_end = block
            .children
            .first()
            .map_or(block.range.end, |child| child.range.start)
            .min(source.len());
        let argument = cards::deck_arguments_in(&source[block.range.start..own_end])
            .into_iter()
            .next()?;
        let argument = argument.trim();
        Some(DeckBlock {
            query: if argument.is_empty() {
                ALL_CARDS.to_owned()
            } else {
                argument.to_owned()
            },
            block_start: block.range.start,
            first_line: block_text(source, block.range.start),
        })
    }

    /// The due cards of the deck `query`, or of every card for [`ALL_CARDS`] or an empty
    /// query, in Logseq's due order at `now` (Unix seconds). With `every`, the deck's every
    /// card, due or not, in the deck's index order, as Logseq's preview mode reviews them
    /// ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L613)).
    pub fn deck_review(
        &self,
        queries: &mut QueryIndex,
        query: &str,
        every: bool,
        today: JournalDate,
        now: i64,
    ) -> Result<DeckReview, QueryFailure> {
        let query = if query.trim() == ALL_CARDS {
            None
        } else {
            cards::deck_query(query)
        };
        self.with_cards(queries, today, |graph, index, found| {
            let deck = cards::deck(
                query.as_deref(),
                found,
                graph,
                today,
                self.journal_formats(),
                now,
            )
            .map_err(QueryFailure::Read)?;
            let next_due = deck
                .cards
                .iter()
                .filter(|&&position| !found[position].schedule.is_due(now))
                .filter_map(|&position| found[position].schedule.next.clone())
                .min();
            let chosen = if every { &deck.cards } else { &deck.due };
            let cards = chosen
                .iter()
                .filter_map(|&position| {
                    let card = &found[position];
                    let PageId::Document(path) = &card.page else {
                        return None;
                    };
                    let document = self.documents.get(&**path)?;
                    let anchor = index.block(card.id).anchor?;
                    let mut breadcrumb: Vec<String> = index
                        .ancestors(card.id)
                        .into_iter()
                        .rev()
                        .filter_map(|id| index.block(id).anchor)
                        .map(|start| block_text(document.source(), start))
                        .collect();
                    breadcrumb.insert(
                        0,
                        document
                            .title
                            .clone()
                            .unwrap_or_else(|| path.display().to_string()),
                    );
                    let (front, back) = card_texts(document.source(), anchor);
                    Some(ReviewCard {
                        path: path.to_path_buf(),
                        block_start: anchor,
                        first_line: block_text(document.source(), anchor),
                        breadcrumb,
                        cloze: front.contains("{{cloze ") || back.contains("{{cloze "),
                        front,
                        back,
                        schedule: card.schedule.clone(),
                    })
                })
                .collect();
            Ok(DeckReview {
                total: deck.total(),
                cards,
                next_due,
            })
        })
    }

    fn with_cards<T>(
        &self,
        queries: &mut QueryIndex,
        today: JournalDate,
        run: impl FnOnce(&QueryGraph<'_, PageId>, &ReferenceIndex<PageId>, &[Card<PageId>]) -> T,
    ) -> T {
        self.refresh_queries(queries);
        let index = queries.index.as_ref().expect("refreshed above");
        let resolve = |name: &str| self.query_page(name);
        let sources: BTreeMap<PageId, &GardenDocument> = self
            .documents
            .values()
            .map(|document| (page_of(document.path()), &document.document))
            .collect();
        let journals: BTreeMap<PageId, JournalDate> = self
            .documents
            .values()
            .filter_map(|document| Some((page_of(document.path()), document.journal?)))
            .collect();
        let graph = QueryGraph::new(
            index,
            &sources,
            &journals,
            &resolve,
            self.journal_formats(),
            today,
        );
        let found = cards::cards(index, &graph, &resolve);
        run(&graph, index, &found)
    }
}

/// The width of a line's leading white space.
fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start_matches([' ', '\t']).len()
}

fn is_bullet(content: &str) -> bool {
    content == "-" || content.starts_with("- ")
}

/// The card's front and back from the source: the block's own lines and its descendants'
/// lines, each without property lines, the front without the card tag.
fn card_texts(source: &str, anchor: usize) -> (String, String) {
    let mut lines = source[anchor..].lines();
    let first = lines.next().unwrap_or_default();
    let level = indent_of(first);
    let mut front = vec![
        first.trim_start_matches([' ', '\t'])[1..]
            .trim_start()
            .to_owned(),
    ];
    let mut back = Vec::new();
    let mut in_children = false;
    for line in lines {
        let content = line.trim_start_matches([' ', '\t']);
        if is_bullet(content) {
            if indent_of(line) <= level {
                break;
            }
            in_children = true;
        }
        if content.is_empty() || (!is_bullet(content) && is_property_line(content)) {
            continue;
        }
        if in_children {
            let cut = line
                .char_indices()
                .take(level + 1)
                .take_while(|(_, c)| *c == ' ' || *c == '\t')
                .count();
            back.push(line[cut..].to_owned());
        } else {
            front.push(content.to_owned());
        }
    }
    let front = strip_card_tag(&front.join("\n"));
    (front, back.join("\n"))
}

/// The text without `#card`, `#[[card]]`, `[[card]]` or `[[Card]]`, as Logseq's review
/// hides the tag.
fn strip_card_tag(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    'scan: while !rest.is_empty() {
        for tag in ["#[[card]]", "[[card]]", "#card"] {
            // Compare bytes: a tag is ASCII, so a match ends on a character boundary, while
            // slicing the text at the tag's length can fall inside a character such as `—`.
            if rest
                .as_bytes()
                .get(..tag.len())
                .is_some_and(|start| start.eq_ignore_ascii_case(tag.as_bytes()))
            {
                let after = &rest[tag.len()..];
                let ends = tag.ends_with("]]")
                    || after
                        .chars()
                        .next()
                        .is_none_or(|c| c.is_whitespace() || ",.;!?".contains(c));
                if ends {
                    rest = after;
                    continue 'scan;
                }
            }
        }
        let c = rest.chars().next().expect("not empty");
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out.lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_front_and_back() {
        let source = "- Intro\n- What does zo do? #card\n  id:: 1\n  card-repeats:: 1\n\t- Opens a fold\n\t  collapsed:: true\n\t\t- under the cursor\n- After\n";
        let (front, back) = card_texts(source, 8);
        assert_eq!(front, "What does zo do?");
        assert_eq!(back, "- Opens a fold\n\t- under the cursor");
    }

    #[test]
    fn strips_each_form_of_the_tag() {
        assert_eq!(strip_card_tag("Q #Card"), "Q");
        assert_eq!(strip_card_tag("[[card]] Q"), "Q");
        assert_eq!(strip_card_tag("Q #[[card]] again"), "Q again");
        assert_eq!(strip_card_tag("Q #cards"), "Q #cards");
        assert_eq!(strip_card_tag("A — B #card"), "A — B");
    }

    #[test]
    fn finds_the_deck_of_the_block_at_an_offset() {
        let mut index = GardenIndex::empty(Path::new("garden"));
        let source = "- Review {{cards [[vim]]}}
- {{cards}}
- Decks
	- {{cards (and [[vim]] [[folds]])}}
- Plain
";
        assert!(index.set_buffer("pages/Decks.md".as_ref(), source.to_owned()));
        let path = Path::new("pages/Decks.md");
        let at = |text: &str| source.find(text).unwrap();
        assert_eq!(
            index.deck_at(path, at("Review")).as_deref(),
            Some("[[vim]]")
        );
        assert_eq!(
            index.deck_at(path, at("- {{cards}}")).as_deref(),
            Some(ALL_CARDS)
        );
        assert_eq!(
            index.deck_at(path, at("(and")).as_deref(),
            Some("(and [[vim]] [[folds]])")
        );
        // A deck in a child block is not its parent's.
        assert_eq!(
            index.deck_block_at(path, at("Review")),
            Some(DeckBlock {
                query: "[[vim]]".to_owned(),
                block_start: 0,
                first_line: "Review {{cards [[vim]]}}".to_owned(),
            })
        );
        assert_eq!(index.deck_at(path, at("Decks")), None);
        assert_eq!(index.deck_at(path, at("Plain")), None);
        assert_eq!(index.deck_at(Path::new("pages/None.md"), 0), None);
    }

    #[test]
    fn every_card_includes_cards_not_due() {
        let mut index = GardenIndex::empty(Path::new("garden"));
        let source = "- New #card
- Later #card
  card-repeats:: 1
  card-next-schedule:: 2099-01-01T00:00:00.000Z
";
        assert!(index.set_buffer("pages/Deck.md".as_ref(), source.to_owned()));
        let mut queries = QueryIndex::default();
        let today = JournalDate::new(2026, 12, 29).unwrap();
        let now = 1_798_502_400;
        let fronts = |review: DeckReview| -> Vec<String> {
            review.cards.into_iter().map(|card| card.front).collect()
        };
        let due = index
            .deck_review(&mut queries, ALL_CARDS, false, today, now)
            .unwrap();
        assert_eq!(due.total, 2);
        assert_eq!(fronts(due), ["New"]);
        let every = index
            .deck_review(&mut queries, ALL_CARDS, true, today, now)
            .unwrap();
        assert_eq!(every.total, 2);
        assert_eq!(fronts(every), ["New", "Later"]);
    }
}
