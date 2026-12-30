//! The problems in one document: references Logseq cannot follow, block ids it will
//! change, links to asset files that do not exist, planning dates whose weekday names
//! another day and, when `logseq/config.edn` sets `:lsg/url-safe-page-names true`, page
//! names that are not URL-safe.
//!
//! [`GardenIndex::problems`] reads what the index already holds and asks the file system
//! once for each asset link of the document, so an editor can ask again after every change.

use std::fmt;
use std::path::{Path, PathBuf};

use super::planning_dates::wrong_weekdays;
use super::rename::title_line;
use super::{GardenIndex, IndexedDocument, OccurrenceKind, PageId, SourceRange, Target, slashes};
use crate::garden::DocumentKind;
use crate::outline::uuid;
use crate::url_safe_names::{describe_parts, unsafe_parts};

/// How serious a [`Problem`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    /// Logseq shows or stores something other than what the text says.
    Error,
    /// The text works, and its author probably meant something else.
    Warning,
}

/// What is wrong at a [`Problem`]'s range.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ProblemKind {
    /// A `((uuid))` or `{{embed ((uuid))}}` whose id no block writes. Holds the id.
    MissingBlock(String),
    /// An `id::` that other blocks also write. Holds the id. Logseq keeps the id on the
    /// block it reads first and gives each other block a new id.
    DuplicateBlockId(String),
    /// A `{{embed [[page]]}}` whose page has no file. Holds the name as written.
    MissingEmbeddedPage(String),
    /// A link or image to a file in `assets/` that does not exist. Holds the file's path
    /// relative to the garden root, with `/` between its parts.
    MissingAsset(String),
    /// A `SCHEDULED:` or `DEADLINE:` date whose weekday names another day. Logseq reads the
    /// date and ignores the weekday, so the agenda shows the date's day.
    WrongWeekday {
        /// The date, `yyyy-MM-dd`.
        date: String,
        /// The weekday as written.
        written: String,
        /// The date's weekday, as Logseq writes it.
        right: String,
    },
    /// A page name that is not URL-safe, in a garden that sets
    /// `:lsg/url-safe-page-names true`.
    UrlUnsafePageName {
        /// The page's name.
        name: String,
        /// What makes the name unsafe, as [`crate::url_safe_names::unsafe_parts`] gives it.
        parts: Vec<String>,
    },
}

impl ProblemKind {
    /// A short name for the kind, the same for every problem of that kind.
    pub fn code(&self) -> &'static str {
        match self {
            Self::MissingBlock(_) => "missing-block",
            Self::DuplicateBlockId(_) => "duplicate-block-id",
            Self::MissingEmbeddedPage(_) => "missing-embedded-page",
            Self::MissingAsset(_) => "missing-asset",
            Self::WrongWeekday { .. } => "wrong-weekday",
            Self::UrlUnsafePageName { .. } => "url-unsafe-page-name",
        }
    }

    pub fn severity(&self) -> Severity {
        match self {
            Self::MissingBlock(_) | Self::DuplicateBlockId(_) => Severity::Error,
            Self::MissingEmbeddedPage(_)
            | Self::MissingAsset(_)
            | Self::WrongWeekday { .. }
            | Self::UrlUnsafePageName { .. } => Severity::Warning,
        }
    }
}

/// One sentence that says what is wrong, without the related locations.
impl fmt::Display for ProblemKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingBlock(id) => write!(f, "No block has the id {id}"),
            Self::DuplicateBlockId(id) => write!(f, "More than one block has the id {id}"),
            Self::MissingEmbeddedPage(name) => {
                write!(f, "The embedded page {name} has no file")
            }
            Self::MissingAsset(path) => write!(f, "The asset file {path} does not exist"),
            Self::WrongWeekday {
                date,
                written,
                right,
            } => write!(f, "{date} is a {right}, and the text says {written}"),
            Self::UrlUnsafePageName { name, parts } => write!(
                f,
                "The page name {name} is not URL-safe: it has {}",
                describe_parts(parts)
            ),
        }
    }
}

/// A place in the garden that a [`Problem`] involves besides its own range.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RelatedLocation {
    /// The document's path relative to the garden root.
    pub path: PathBuf,
    pub range: SourceRange,
}

/// One problem in a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub kind: ProblemKind,
    /// The source the problem marks: the whole reference, embed, link or image, the value
    /// of an `id::`, or a planning date's weekday.
    pub range: SourceRange,
    /// For a duplicated id, the value of every other `id::` that writes it, in the order
    /// Logseq reads them. Empty for the other kinds.
    pub related: Vec<RelatedLocation>,
}

impl Problem {
    pub fn severity(&self) -> Severity {
        self.kind.severity()
    }

    /// One sentence that says what is wrong.
    pub fn message(&self) -> String {
        self.kind.to_string()
    }
}

impl GardenIndex {
    /// The problems in the document at `path`, in source order: block references and block
    /// embeds whose block is missing, `id::` values that other blocks also write, page
    /// embeds whose page has no file, links and images whose file in `assets/` does not
    /// exist, and planning dates whose weekday names another day. A page link or tag to a page without a file is how Logseq creates a page, so
    /// it is no problem. A path without a document gives nothing.
    ///
    /// In a garden that sets `:lsg/url-safe-page-names true`, a page whose name is not
    /// URL-safe gets a [`ProblemKind::UrlUnsafePageName`] on its `title::` value, or on its
    /// first line when it has none.
    pub fn problems(&self, path: &Path) -> Vec<Problem> {
        match self.document(path) {
            Some(document) => self.problems_in(document),
            None => Vec::new(),
        }
    }

    /// The problems [`Self::problems`] finds, in `document`, which may be a parse of text
    /// the index does not hold, such as [`Self::detached`] gives for an editor's unsaved
    /// text.
    pub fn problems_in(&self, document: &IndexedDocument) -> Vec<Problem> {
        let path = document.path();
        let mut problems = Vec::new();
        for occurrence in &document.occurrences {
            let kind = match (occurrence.kind, &occurrence.target) {
                (
                    OccurrenceKind::BlockReference | OccurrenceKind::BlockEmbed,
                    Target::Block(id),
                ) if uuid(id).is_some() && !self.block_ids.contains_key(id) => {
                    ProblemKind::MissingBlock(id.clone())
                }
                (OccurrenceKind::PageEmbed, Target::Page(name))
                    if matches!(self.page_id(name), PageId::Journal(_) | PageId::Name(_)) =>
                {
                    ProblemKind::MissingEmbeddedPage(name.trim().to_owned())
                }
                _ => continue,
            };
            problems.push(Problem {
                kind,
                range: occurrence.range,
                related: Vec::new(),
            });
        }
        for link in &document.asset_links {
            if !self.root.join(&link.path).exists() {
                problems.push(Problem {
                    kind: ProblemKind::MissingAsset(slashes(&link.path)),
                    range: link.range,
                    related: Vec::new(),
                });
            }
        }
        for wrong in wrong_weekdays(document.source()) {
            problems.push(Problem {
                kind: ProblemKind::WrongWeekday {
                    date: wrong.date,
                    written: wrong.written,
                    right: wrong.right,
                },
                range: wrong.range,
                related: Vec::new(),
            });
        }
        for site in &document.block_ids {
            if self
                .block_ids
                .get(&site.id)
                .is_none_or(|sites| sites.len() < 2)
            {
                continue;
            }
            let related = self
                .block_id_sites(&site.id)
                .into_iter()
                .filter(|other| {
                    other.document.path() != path || other.site.block_start != site.block_start
                })
                .map(|other| RelatedLocation {
                    path: other.document.path().to_path_buf(),
                    range: other.site.range,
                })
                .collect();
            problems.push(Problem {
                kind: ProblemKind::DuplicateBlockId(site.id.clone()),
                range: site.range,
                related,
            });
        }
        if let Some(problem) = self.url_unsafe_page_name(document) {
            problems.push(problem);
        }
        problems.sort_by_key(|problem| (problem.range.start, problem.range.end));
        problems
    }
}

impl GardenIndex {
    /// The URL-safe name problem of a page, when `logseq/config.edn` sets
    /// `:lsg/url-safe-page-names true`.
    fn url_unsafe_page_name(&self, document: &IndexedDocument) -> Option<Problem> {
        if !self.settings().url_safe_page_names || document.document.kind != DocumentKind::Page {
            return None;
        }
        let name = document.title.as_deref()?;
        let parts = unsafe_parts(name);
        if parts.is_empty() {
            return None;
        }
        let range = title_line(document).unwrap_or_else(|| {
            let source = document.source();
            let end = source.find('\n').unwrap_or(source.len());
            let end = if source[..end].ends_with('\r') {
                end - 1
            } else {
                end
            };
            SourceRange::new(0, end)
        });
        Some(Problem {
            kind: ProblemKind::UrlUnsafePageName {
                name: name.to_owned(),
                parts,
            },
            range,
            related: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use crate::index::CONFIG_PATH;

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    /// A temporary folder, removed when the value drops.
    struct Folder(PathBuf);

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// A garden with these files, loaded.
    fn garden(files: &[(&str, &str)]) -> (Folder, GardenIndex) {
        let root = std::env::temp_dir().join(format!(
            "lsg-problems-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let folder = Folder(root);
        let config = (CONFIG_PATH, "{:file/name-format :triple-lowbar}\n");
        for (path, text) in files.iter().chain([&config]) {
            let path = folder.0.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let index = GardenIndex::load(&folder.0).unwrap();
        (folder, index)
    }

    const DEAD: &str = "66f1a2b0-0000-4000-8000-00000000dead";
    const SHARED: &str = "66f1a2b0-0000-4000-8000-000000000003";

    fn summary(index: &GardenIndex, path: &str) -> Vec<(String, Severity, String, Vec<String>)> {
        let document = index.document(path.as_ref());
        index
            .problems(path.as_ref())
            .into_iter()
            .map(|problem| {
                let related = problem
                    .related
                    .iter()
                    .map(|place| {
                        let other = index.document(&place.path).unwrap();
                        format!(
                            "{}:{}",
                            place.path.display(),
                            place.range.text(other.source())
                        )
                    })
                    .collect();
                (
                    problem.kind.code().to_owned(),
                    problem.severity(),
                    problem.range.text(document.unwrap().source()).to_owned(),
                    related,
                )
            })
            .collect()
    }

    #[test]
    fn reports_missing_blocks_duplicate_ids_and_embeds_of_missing_pages() {
        let (_folder, mut index) = garden(&[
            (
                "pages/Notes.md",
                &format!(
                    "- (({DEAD})) and {{{{embed (({DEAD}))}}}}\n- {{{{embed [[Quince]]}}}} {{{{embed [[Pyrus]]}}}}\n- Kept\n  id:: {SHARED}\n"
                ),
            ),
            (
                "pages/Pear.md",
                &format!("alias:: Pyrus\n\n- Ripens\n  id:: {SHARED}\n"),
            ),
        ]);
        assert_eq!(
            summary(&index, "pages/Notes.md"),
            [
                (
                    "missing-block".to_owned(),
                    Severity::Error,
                    format!("(({DEAD}))"),
                    vec![]
                ),
                (
                    "missing-block".to_owned(),
                    Severity::Error,
                    format!("{{{{embed (({DEAD}))}}}}"),
                    vec![]
                ),
                (
                    "missing-embedded-page".to_owned(),
                    Severity::Warning,
                    "{{embed [[Quince]]}}".to_owned(),
                    vec![]
                ),
                (
                    "duplicate-block-id".to_owned(),
                    Severity::Error,
                    SHARED.to_owned(),
                    vec![format!("pages/Pear.md:{SHARED}")]
                ),
            ]
        );
        assert_eq!(
            summary(&index, "pages/Pear.md"),
            [(
                "duplicate-block-id".to_owned(),
                Severity::Error,
                SHARED.to_owned(),
                vec![format!("pages/Notes.md:{SHARED}")]
            )]
        );
        let messages: Vec<String> = index
            .problems("pages/Notes.md".as_ref())
            .iter()
            .map(Problem::message)
            .collect();
        assert_eq!(messages[0], format!("No block has the id {DEAD}"));
        assert_eq!(messages[2], "The embedded page Quince has no file");
        assert_eq!(
            messages[3],
            format!("More than one block has the id {SHARED}")
        );

        // A buffer of another page writes the missing id and drops the shared one.
        index.set_buffer(
            "pages/Pear.md".as_ref(),
            format!("alias:: Pyrus\n\n- Ripens\n  id:: {DEAD}\n"),
        );
        assert_eq!(
            summary(&index, "pages/Notes.md"),
            [(
                "missing-embedded-page".to_owned(),
                Severity::Warning,
                "{{embed [[Quince]]}}".to_owned(),
                vec![]
            )]
        );
        assert_eq!(summary(&index, "pages/Pear.md"), []);
        assert_eq!(index.problems("pages/Absent.md".as_ref()), []);
    }

    #[test]
    fn a_page_name_that_is_not_url_safe_is_a_warning_when_the_key_is_true() {
        let (folder, mut index) = garden(&[
            ("pages/Pear tart.md", "- Bake at 180\n"),
            (
                "pages/Music___Note___4___G%23.md",
                "type:: note\ntitle:: Music/Note/4/G#\n\n- Sharp\n",
            ),
            ("pages/Pear-tart.md", "- Safe\n"),
            ("journals/2026_12_05.md", "- Today\n"),
        ]);
        let unsafe_names = |index: &GardenIndex| -> Vec<(String, String, String)> {
            index
                .documents()
                .flat_map(|document| {
                    index
                        .problems(document.path())
                        .into_iter()
                        .map(move |problem| (document, problem))
                })
                .filter(|(_, problem)| problem.kind.code() == "url-unsafe-page-name")
                .map(|(document, problem)| {
                    (
                        slashes(document.path()),
                        problem.range.text(document.source()).to_owned(),
                        problem.message(),
                    )
                })
                .collect()
        };
        assert_eq!(unsafe_names(&index), []);
        fs::write(
            folder.0.join(CONFIG_PATH),
            "{:file/name-format :triple-lowbar :lsg/url-safe-page-names true}\n",
        )
        .unwrap();
        index.reload(&mut |_, _| {}).unwrap();
        assert_eq!(
            unsafe_names(&index),
            [
                (
                    "pages/Music___Note___4___G%23.md".to_owned(),
                    "Music/Note/4/G#".to_owned(),
                    "The page name Music/Note/4/G# is not URL-safe: it has #".to_owned()
                ),
                (
                    "pages/Pear tart.md".to_owned(),
                    "- Bake at 180".to_owned(),
                    "The page name Pear tart is not URL-safe: it has a space".to_owned()
                ),
            ]
        );
        let warning = &index.problems("pages/Pear tart.md".as_ref())[0];
        assert_eq!(warning.severity(), Severity::Warning);
    }

    #[test]
    fn a_page_without_a_file_is_no_problem_outside_an_embed() {
        let (_folder, index) = garden(&[(
            "pages/Notes.md",
            "tags:: Quince, [[Medlar]]\n\n- [[Fruit/Quince]] #quince #[[two words]] [label]([[Sloe]])\n- [[Jan 5th, 2026]] ((not an id)) {{embed ((also no id))}}\n",
        )]);
        assert_eq!(index.problems("pages/Notes.md".as_ref()), []);
    }

    #[test]
    fn a_link_to_a_missing_asset_file_is_a_warning_until_the_file_exists() {
        let (folder, index) = garden(&[
            (
                "pages/Notes.md",
                "- ![photo](../assets/photo.png) [paper](../assets/Papers/paper%20one.pdf)\n- ![kept](../assets/kept.png) [site](https://example.com/assets/gone.png)\n",
            ),
            ("assets/kept.png", "png"),
        ]);
        assert_eq!(
            summary(&index, "pages/Notes.md"),
            [
                (
                    "missing-asset".to_owned(),
                    Severity::Warning,
                    "![photo](../assets/photo.png)".to_owned(),
                    vec![]
                ),
                (
                    "missing-asset".to_owned(),
                    Severity::Warning,
                    "[paper](../assets/Papers/paper%20one.pdf)".to_owned(),
                    vec![]
                ),
            ]
        );
        let messages: Vec<String> = index
            .problems("pages/Notes.md".as_ref())
            .iter()
            .map(Problem::message)
            .collect();
        assert_eq!(
            messages,
            [
                "The asset file assets/photo.png does not exist",
                "The asset file assets/Papers/paper one.pdf does not exist"
            ]
        );

        // The index reads no asset file, so the same index sees a file that appears.
        fs::write(folder.0.join("assets/photo.png"), "png").unwrap();
        fs::create_dir_all(folder.0.join("assets/Papers")).unwrap();
        fs::write(folder.0.join("assets/Papers/paper one.pdf"), "pdf").unwrap();
        assert_eq!(summary(&index, "pages/Notes.md"), []);
    }

    #[test]
    fn a_planning_date_whose_weekday_names_another_day_is_a_warning() {
        let (_folder, index) = garden(&[(
            "pages/Notes.md",
            "- TODO Sow\n  SCHEDULED: <2026-12-04 Mon 10:00>\n- TODO Reap\n  DEADLINE: <2026-12-05 Sat>\n",
        )]);
        assert_eq!(
            summary(&index, "pages/Notes.md"),
            [(
                "wrong-weekday".to_owned(),
                Severity::Warning,
                "Mon".to_owned(),
                vec![]
            )]
        );
        assert_eq!(
            index.problems("pages/Notes.md".as_ref())[0].message(),
            "2026-12-04 is a Fri, and the text says Mon"
        );
    }

    #[test]
    fn two_blocks_of_one_document_with_the_same_id_name_each_other() {
        let (_folder, index) = garden(&[(
            "pages/Notes.md",
            &format!("- One\n  id:: {SHARED}\n- Two\n  id:: {SHARED}\n- Three\n  id:: {SHARED}\n"),
        )]);
        let problems = index.problems("pages/Notes.md".as_ref());
        assert_eq!(problems.len(), 3);
        for problem in &problems {
            assert_eq!(problem.related.len(), 2);
            assert!(
                problem
                    .related
                    .iter()
                    .all(|place| place.range != problem.range)
            );
        }
    }
}
