//! The garden's templates, the blocks that write `template:: name`, and the lines Logseq's
//! `/Template` command writes from one.
//!
//! Logseq 0.10.15 copies the template block and its children, or only the children when the
//! block writes `template-including-parent:: false`. It leaves out the `template::`,
//! `template-including-parent::` and `id::` properties, and replaces dynamic variables such
//! as `<% today %>`
//! ([`insert-template!` in `editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2125-L2189),
//! [`resolve-dynamic-template!` in `template.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/template.cljs#L25-L46)).

use std::collections::BTreeSet;

use super::logbook::ClockTime;
use super::{GardenIndex, TreeBlock, block_tree};
use crate::journals::JournalDate;

/// The properties Logseq leaves out of the blocks it copies from a template.
const LEFT_OUT: [&str; 3] = ["template", "template-including-parent", "id"];

/// A block that writes `template:: name`.
pub(super) struct Template {
    /// The name as the property's value writes it.
    pub name: String,
    /// The block's lines and its children's, as the page writes them.
    text: String,
    /// Whether the template block itself is copied, which `template-including-parent:: false`
    /// turns off.
    including_parent: bool,
}

/// The blocks of the template that `:default-templates {:journals "name"}` names, as Logseq
/// writes them into a new journal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalTemplate {
    /// The template's name.
    pub name: String,
    /// The journal's text: one line per line of the template's blocks, from no indent.
    pub text: String,
}

/// What a template's dynamic variables read: the time, and the title of the page the
/// template goes in.
pub(super) struct Variables<'a> {
    pub now: Option<ClockTime>,
    pub page: Option<&'a str>,
}

impl GardenIndex {
    /// Every template of the garden, one per name in any case, sorted by name. A template
    /// in the page properties before the first bullet is left out.
    pub(super) fn templates(&self) -> Vec<Template> {
        let mut templates = Vec::new();
        let mut seen = BTreeSet::new();
        for document in self.documents() {
            let starts: Vec<usize> = document
                .properties
                .iter()
                .filter(|line| line.key == "template" && !line.value.is_empty())
                .map(|line| line.block_start)
                .collect();
            if starts.is_empty() {
                continue;
            }
            let source = &document.document.source;
            let tree = block_tree(source);
            for start in starts {
                let Some(block) = block_at(&tree.blocks, start) else {
                    continue;
                };
                let property = |key: &str| {
                    document
                        .properties
                        .iter()
                        .find(|line| line.block_start == start && line.key == key)
                        .map(|line| line.value.as_str())
                };
                let name = property("template").unwrap_or_default().to_owned();
                if !seen.insert(name.to_lowercase()) {
                    continue;
                }
                let including_parent = !property("template-including-parent")
                    .is_some_and(|value| value.eq_ignore_ascii_case("false"));
                templates.push(Template {
                    name,
                    text: source[block.range.start..block.range.end.min(source.len())].to_owned(),
                    including_parent,
                });
            }
        }
        templates.sort_by_key(|template| template.name.to_lowercase());
        templates
    }

    /// Whether a block of the garden writes `template::` with `name`, compared in lower case,
    /// as Logseq 0.10.15's
    /// [`template-exists?`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L720-L726)
    /// compares them before Make a Template writes a name.
    pub fn has_template(&self, name: &str) -> bool {
        let name = name.to_lowercase();
        self.documents().any(|document| {
            document
                .properties
                .iter()
                .any(|line| line.key == "template" && line.value.to_lowercase() == name)
        })
    }

    /// The blocks Logseq writes into the journal of `date` when it creates the journal, from
    /// the template that `:default-templates {:journals "name"}` names, with `<% current page %>`
    /// naming the journal. `None` when the setting is missing or names no template, as in
    /// Logseq's [`:journal/insert-template`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/events.cljs#L723-L731),
    /// which looks the template up by its exact name.
    pub fn journal_template(
        &self,
        date: JournalDate,
        now: Option<ClockTime>,
    ) -> Option<JournalTemplate> {
        let name = self.settings.journal_template.as_deref()?;
        let template = self
            .templates()
            .into_iter()
            .find(|template| template.name == name)?;
        let page = self.journal_title(date);
        let variables = Variables {
            now,
            page: Some(&page),
        };
        let lines = self.template_lines(&template, &variables)?;
        Some(JournalTemplate {
            name: template.name,
            text: lines.join("\n"),
        })
    }

    /// The template Logseq writes into the journal of `date` when it creates the journal:
    /// [`Self::journal_template`] when `date` is `today` or later and the journal's `text` is
    /// missing or only white space, and `None` otherwise. Logseq 0.10.15's
    /// [`create-today-journal!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L823-L850)
    /// writes it into today's journal when the file is missing or blank, and `lsg` also
    /// writes it into a later day's, which Logseq creates empty and fills the same way.
    pub fn new_journal_template(
        &self,
        date: JournalDate,
        today: JournalDate,
        text: Option<&str>,
        now: Option<ClockTime>,
    ) -> Option<JournalTemplate> {
        if date < today || text.is_some_and(|text| !text.trim().is_empty()) {
            return None;
        }
        self.journal_template(date, now)
    }

    /// The lines `template` writes, from its root block at no indent: each block's line
    /// starts with `- `. `None` when the template writes no block, such as a template that
    /// leaves out its parent and has no children.
    pub(super) fn template_lines(
        &self,
        template: &Template,
        variables: &Variables,
    ) -> Option<Vec<String>> {
        let lines: Vec<&str> = template
            .text
            .split('\n')
            .map(|line| line.trim_end_matches('\r'))
            .collect();
        let lines = if template.including_parent {
            &lines[..]
        } else {
            let root = indent_of(lines.first()?);
            let child = lines
                .iter()
                .position(|line| is_bullet(line) && indent_of(line).len() > root.len())?;
            &lines[child..]
        };
        let root = indent_of(lines.first()?);
        let mut written = Vec::new();
        // The bullet of a block whose first line was a property left out, written before the
        // block's next line that stays.
        let mut pending: Option<String> = None;
        for line in lines {
            let relative = line.strip_prefix(root).unwrap_or(line.trim_start());
            let own = relative.trim_start_matches([' ', '\t']);
            let bullet = is_bullet(relative);
            let content = if bullet { own[1..].trim_start() } else { own };
            let left_out = left_out(content);
            if bullet {
                if let Some(prefix) = pending.take() {
                    written.push(format!("{prefix}-"));
                }
                if left_out {
                    pending = Some(relative[..relative.len() - own.len()].to_owned());
                    continue;
                }
                written.push(self.resolved(relative, variables));
            } else if !left_out {
                match pending.take() {
                    Some(prefix) => {
                        written.push(self.resolved(&format!("{prefix}- {content}"), variables));
                    }
                    None => written.push(self.resolved(relative, variables)),
                }
            }
        }
        if let Some(prefix) = pending {
            written.push(format!("{prefix}-"));
        }
        (!written.is_empty()).then_some(written)
    }

    /// `line` with its dynamic variables replaced: `<% today %>`, `<% yesterday %>` and
    /// `<% tomorrow %>` with a link to the day's journal, `<% time %>` with the time,
    /// `<% current page %>` with a link to the page, and `<% %>` with nothing. A variable
    /// that needs a time the server lacks, and one Logseq reads as a date in words, such as
    /// `<% next friday %>`, stays as written.
    fn resolved(&self, line: &str, variables: &Variables) -> String {
        let mut result = String::new();
        let mut rest = line;
        while let Some(start) = rest.find("<%") {
            let after = &rest[start + 2..];
            let Some(end) = after.find("%>").filter(|_| !after.starts_with('%')) else {
                result.push_str(&rest[..start + 2]);
                rest = after;
                continue;
            };
            let name = after[..end].trim().to_lowercase();
            let today = variables.now.map(ClockTime::date);
            let day = |days: i64| {
                today.map(|today| {
                    let date = JournalDate::from_unix_days(today.unix_days() + days);
                    format!("[[{}]]", self.journal_title(date))
                })
            };
            let value = match name.as_str() {
                "" => Some(String::new()),
                "today" => day(0),
                "yesterday" => day(-1),
                "tomorrow" => day(1),
                "time" => variables
                    .now
                    .map(|now| format!("{:02}:{:02}", now.hour(), now.minute())),
                "current page" => match variables.page {
                    Some(page) => Some(format!("[[{page}]]")),
                    None => day(0),
                },
                _ => None,
            };
            result.push_str(&rest[..start]);
            match value {
                Some(value) => result.push_str(&value),
                None => result.push_str(&rest[start..start + 2 + end + 2]),
            }
            rest = &after[end + 2..];
        }
        result.push_str(rest);
        result
    }
}

/// The block whose bullet's line starts at `start`.
fn block_at(blocks: &[TreeBlock], start: usize) -> Option<&TreeBlock> {
    blocks.iter().find_map(|block| {
        if block.range.start == start {
            Some(block)
        } else {
            block_at(&block.children, start)
        }
    })
}

/// The white space a line starts with.
fn indent_of(line: &str) -> &str {
    &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
}

/// Whether a line holds a bullet: `-` and a space, or `-` alone, after its indent.
fn is_bullet(line: &str) -> bool {
    let own = line.trim_start_matches([' ', '\t']);
    own == "-" || own.starts_with("- ") || own.starts_with("-\t")
}

/// Whether `content`, a line without its indent and bullet, is the line of a property Logseq
/// leaves out of a template's blocks.
fn left_out(content: &str) -> bool {
    content.split_once("::").is_some_and(|(key, value)| {
        LEFT_OUT.iter().any(|left| key.eq_ignore_ascii_case(left))
            && (value.is_empty() || value.starts_with(char::is_whitespace))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAILY: &str = "- Daily\n  template:: Daily\n  template-including-parent:: false\n\t- Morning at <% time %> on <% current page %>\n\t- Tasks\n";

    fn index(template: Option<&str>) -> GardenIndex {
        let mut index = GardenIndex::empty(std::path::Path::new("garden"));
        index.settings.journal_template = template.map(str::to_owned);
        assert!(index.set_buffer("pages/Templates.md".as_ref(), DAILY.to_owned()));
        index
    }

    #[test]
    fn a_template_name_is_taken_in_any_letter_case() {
        let index = index(None);
        assert!(index.has_template("Daily"));
        assert!(index.has_template("daily"));
        assert!(!index.has_template("Weekly"));
    }

    #[test]
    fn the_journal_template_writes_its_blocks_for_the_journal() {
        let date = JournalDate::from_unix_days(20_793);
        let now = ClockTime::new(date, 8, 5, 0);
        let written = index(Some("Daily")).journal_template(date, now).unwrap();
        assert_eq!(written.name, "Daily");
        assert_eq!(
            written.text,
            format!(
                "- Morning at 08:05 on [[{}]]\n- Tasks",
                index(None).journal_title(date)
            )
        );
    }

    #[test]
    fn no_journal_template_without_a_setting_that_names_one() {
        let date = JournalDate::from_unix_days(20_793);
        assert_eq!(index(None).journal_template(date, None), None);
        assert_eq!(index(Some("daily")).journal_template(date, None), None);
        assert_eq!(index(Some("Weekly")).journal_template(date, None), None);
    }

    #[test]
    fn a_new_journal_of_today_or_later_gets_the_template() {
        let today = JournalDate::from_unix_days(20_793);
        let yesterday = JournalDate::from_unix_days(20_792);
        let tomorrow = JournalDate::from_unix_days(20_794);
        let index = index(Some("Daily"));
        assert!(
            index
                .new_journal_template(today, today, None, None)
                .is_some()
        );
        assert!(
            index
                .new_journal_template(today, today, Some(" \n"), None)
                .is_some()
        );
        assert!(
            index
                .new_journal_template(tomorrow, today, None, None)
                .is_some()
        );
        assert_eq!(
            index.new_journal_template(yesterday, today, None, None),
            None
        );
        assert_eq!(
            index.new_journal_template(today, today, Some("- Met Ana\n"), None),
            None
        );
    }
}
