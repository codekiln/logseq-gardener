//! Logseq's block commands: `<query`, `<src`, `<quote` and the rest, typed where the text of
//! a line starts.
//!
//! Logseq 0.10.15 lists these commands after `<` and writes the chosen one as an empty
//! `#+BEGIN_…` block, or as a code fence for `Src`, with the cursor inside
//! ([`block-commands-map` and `->block` in `commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L155-L216)).
//! The typed text matches the names as Logseq's fuzzy search matches them.

use super::completion::{Candidate, CandidateKind};
use crate::search::fuzzy_score;

/// Each command's name, its block type and the text after `#+BEGIN_<TYPE>`, in Logseq's
/// order.
const BLOCK_COMMANDS: [(&str, &str, &str); 16] = [
    ("Quote", "quote", ""),
    ("Src", "src", ""),
    ("Query", "query", ""),
    ("Latex export", "export", "latex"),
    ("Note", "note", ""),
    ("Tip", "tip", ""),
    ("Important", "important", ""),
    ("Caution", "caution", ""),
    ("Pinned", "pinned", ""),
    ("Warning", "warning", ""),
    ("Example", "example", ""),
    ("Export", "export", ""),
    ("Verse", "verse", ""),
    ("Ascii", "export", "ascii"),
    ("Center", "center", ""),
    ("Comment", "comment", ""),
];

/// The block commands whose names match `typed`, best first, each writing its block with
/// `indent` before every line after the first. With nothing typed, every command in
/// Logseq's order.
pub(super) fn block_command_candidates(typed: &str, indent: &str) -> Vec<Candidate> {
    ranked(BLOCK_COMMANDS.iter().map(|(name, ..)| *name), typed)
        .into_iter()
        .map(|at| {
            let (name, kind, optional) = BLOCK_COMMANDS[at];
            let (insert, cursor) = written(kind, optional, indent);
            Candidate {
                kind: CandidateKind::BlockCommand,
                label: name.to_owned(),
                insert,
                // The replaced text starts with the `<`, and a client matches the filter
                // text against it.
                filter: format!("<{name}"),
                day: None,
                page: None,
                uses: None,
                write_id: None,
                cursor: Some(cursor),
                block_edits: Vec::new(),
                block_text: None,
                second_stop: None,
            }
        })
        .collect()
}

/// The positions of command names, such as a live view plugin's `/` commands, that match
/// `typed`, the text after the `/`, ranked as `lsg`'s own `/` commands are.
pub fn rank_commands(names: &[String], typed: &str) -> Vec<usize> {
    ranked(names.iter().map(String::as_str), typed)
}

/// The positions of the `names` that match `typed` as Logseq's fuzzy search matches them,
/// best first, and every position in order when nothing is typed.
pub(super) fn ranked<'a>(names: impl Iterator<Item = &'a str>, typed: &str) -> Vec<usize> {
    let query = typed.to_lowercase();
    let mut scored: Vec<(f64, usize)> = names
        .enumerate()
        .map(|(at, name)| {
            let score = if query.is_empty() {
                1.0
            } else {
                fuzzy_score(&query, &name.to_lowercase())
            };
            (score, at)
        })
        .filter(|(score, _)| *score > 0.0)
        .collect();
    // A stable sort keeps the given order among equal scores.
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    scored.into_iter().map(|(_, at)| at).collect()
}

/// The block a command writes, and the offset in it where the cursor goes: on the empty
/// line inside a block, or after the opening backticks of a code fence, where the language
/// goes.
fn written(kind: &str, optional: &str, indent: &str) -> (String, usize) {
    if kind == "src" {
        let open = "```";
        return (format!("{open}\n{indent}\n{indent}```"), open.len());
    }
    let upper = kind.to_uppercase();
    let open = if optional.is_empty() {
        format!("#+BEGIN_{upper}")
    } else {
        format!("#+BEGIN_{upper} {optional}")
    };
    let cursor = open.len() + 1 + indent.len();
    (format!("{open}\n{indent}\n{indent}#+END_{upper}"), cursor)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plugin_commands_rank_in_registration_order_among_equals() {
        let names = ["Insert sunny", "Add checklist", "Insert rainy"].map(String::from);
        assert_eq!(rank_commands(&names, ""), vec![0, 1, 2]);
        assert_eq!(rank_commands(&names, "check"), vec![1]);
        let inserts = rank_commands(&names, "insert");
        assert_eq!(inserts, vec![0, 2]);
    }

    fn labels(candidates: &[Candidate]) -> Vec<&str> {
        candidates.iter().map(|c| c.label.as_str()).collect()
    }

    #[test]
    fn offers_every_command_in_logseqs_order_after_a_bare_angle_bracket() {
        let all = block_command_candidates("", "");
        assert_eq!(all.len(), BLOCK_COMMANDS.len());
        assert_eq!(labels(&all)[..3], ["Quote", "Src", "Query"]);
    }

    #[test]
    fn matches_names_by_fuzzy_search() {
        assert_eq!(labels(&block_command_candidates("que", ""))[0], "Query");
        assert_eq!(
            labels(&block_command_candidates("Q", ""))[..2],
            ["Quote", "Query"]
        );
        assert_eq!(
            labels(&block_command_candidates("latex", "")),
            ["Latex export"]
        );
        assert!(block_command_candidates("zz", "").is_empty());
    }

    #[test]
    fn writes_the_block_at_the_indent_with_the_cursor_inside() {
        let query = &block_command_candidates("query", "\t  ")[0];
        assert_eq!(query.insert, "#+BEGIN_QUERY\n\t  \n\t  #+END_QUERY");
        assert_eq!(
            &query.insert[..query.cursor.unwrap()],
            "#+BEGIN_QUERY\n\t  "
        );

        let latex = &block_command_candidates("latex", "")[0];
        assert_eq!(latex.insert, "#+BEGIN_EXPORT latex\n\n#+END_EXPORT");

        let src = &block_command_candidates("src", "  ")[0];
        assert_eq!(src.insert, "```\n  \n  ```");
        assert_eq!(&src.insert[..src.cursor.unwrap()], "```");
    }
}
