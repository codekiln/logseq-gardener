//! Page names that are URL-safe: the page name, its file name and its published URL are the
//! same string, apart from `/` becoming `___` in the file name.
//!
//! A segment of a name between `/` is safe when it holds only letters, digits, `-`, `.`, `_`
//! and `~`, the characters a readable URL keeps as written, does not start with `.`, and has
//! no `_` that Logseq's `:triple-lowbar` file name escapes beside a `/`. A letter outside
//! ASCII counts as safe, because a browser shows it as written. [`url_safe_name`] suggests a
//! safe name when the change is obvious.
//!
//! ```
//! use logseq_gardener_sdk::url_safe_names::{unsafe_parts, url_safe_name};
//!
//! assert_eq!(unsafe_parts("Music/Note/4/G#"), ["#"]);
//! assert_eq!(unsafe_parts("Link a Page, Follow It"), ["a space", ","]);
//! assert!(unsafe_parts("Music/Note/4/G-sharp").is_empty());
//! assert_eq!(url_safe_name("Music/Note/4/G#").as_deref(), Some("Music/Note/4/G-sharp"));
//! assert_eq!(url_safe_name("Pear tart").as_deref(), Some("Pear-tart"));
//! assert_eq!(url_safe_name("Plan *draft*"), None);
//! ```

use crate::file_names::page_file_name;
use crate::page_titles::FilenameFormat;

/// Whether a readable URL keeps `c` as written: an RFC 3986 unreserved character, or a
/// character outside ASCII, which a browser shows as written.
fn kept(c: char) -> bool {
    !c.is_ascii() || c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_' | '~')
}

/// What makes a page name unsafe, each as the message shows it, in order of first
/// appearance: `a space` for white space, each other character the readable URL
/// percent-encodes, then `a leading .` and `_ beside a /`. Empty for a safe name.
pub fn unsafe_parts(name: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    let mut push = |part: String| {
        if !parts.contains(&part) {
            parts.push(part);
        }
    };
    for c in name.chars() {
        if c.is_whitespace() {
            push("a space".to_owned());
        } else if c != '/' && !kept(c) {
            push(c.to_string());
        }
    }
    if name.split('/').any(|segment| segment.starts_with('.')) {
        push("a leading .".to_owned());
    }
    if page_file_name(name, FilenameFormat::TripleLowbar).contains("%5F") {
        push("_ beside a /".to_owned());
    }
    parts
}

/// The parts of [`unsafe_parts`] as one phrase: `a space`, `a space and #`, or
/// `a space, # and ?`.
pub fn describe_parts(parts: &[String]) -> String {
    match parts.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        Some((last, _)) => last.clone(),
        None => String::new(),
    }
}

/// A URL-safe name for a page, or `None` when the change is not obvious or the name is
/// safe already.
///
/// Each segment between `/` changes on its own. A `#` that ends a word made of one letter
/// from `A` to `G`, as in `G#`, becomes `-sharp`. The characters `?`, `"`, `,`, `'`, `!`,
/// `(` and `)` are dropped, and so is a `:` before white space or at the end of the segment.
/// The segment is then split into words at white space, words made only of hyphens are
/// dropped, and the rest are joined with `-`. When the suggestion is still unsafe or leaves
/// a segment empty, the function returns `None`.
pub fn url_safe_name(name: &str) -> Option<String> {
    if unsafe_parts(name).is_empty() {
        return None;
    }
    let segments: Option<Vec<String>> = name.split('/').map(segment).collect();
    let suggestion = segments?.join("/");
    (unsafe_parts(&suggestion).is_empty() && !suggestion.is_empty()).then_some(suggestion)
}

fn segment(segment: &str) -> Option<String> {
    let chars: Vec<char> = segment.chars().collect();
    let ends_word = |index: usize| {
        chars
            .get(index)
            .is_none_or(|c| c.is_whitespace() || *c == '-')
    };
    let starts_word =
        |index: usize| index == 0 || chars[index - 1].is_whitespace() || chars[index - 1] == '-';
    let mut text = String::with_capacity(segment.len());
    for (index, &c) in chars.iter().enumerate() {
        match c {
            '#' if index > 0
                && ('A'..='G').contains(&chars[index - 1])
                && starts_word(index - 1)
                && ends_word(index + 1) =>
            {
                text.push_str(" sharp");
            }
            '?' | '"' | ',' | '\'' | '!' | '(' | ')' => {}
            ':' if ends_word(index + 1) && chars.get(index + 1) != Some(&'-') => {}
            c => text.push(c),
        }
    }
    let words: Vec<&str> = text
        .split_whitespace()
        .filter(|word| !word.chars().all(|c| c == '-'))
        .collect();
    (!words.is_empty()).then(|| words.join("-"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_what_makes_a_name_unsafe() {
        assert_eq!(unsafe_parts("Pear tart"), ["a space"]);
        assert_eq!(unsafe_parts("G# major?"), ["#", "a space", "?"]);
        assert_eq!(unsafe_parts("Rate 50%25"), ["a space", "%"]);
        assert_eq!(unsafe_parts(".hidden"), ["a leading ."]);
        assert_eq!(unsafe_parts("Fruit/_draft"), ["_ beside a /"]);
        assert_eq!(unsafe_parts("Fruit/.hidden"), ["a leading ."]);
        // Every ASCII character the readable URL percent-encodes.
        assert_eq!(unsafe_parts("50%"), ["%"]);
        assert_eq!(unsafe_parts("Q&A"), ["&"]);
        assert_eq!(unsafe_parts("Link a Page, Follow It"), ["a space", ","]);
        assert_eq!(
            unsafe_parts("Rock'n'Roll(live)!+=@;$[]{}^`"),
            [
                "'", "(", ")", "!", "+", "=", "@", ";", "$", "[", "]", "{", "}", "^", "`"
            ]
        );
        for safe in [
            "Pear-tart",
            "Fruit/Pear",
            "Node.js",
            "snake_case",
            "Tilde~",
            "Person/Grégory-Pakosz",
            "Café/Crème-brûlée",
        ] {
            assert!(unsafe_parts(safe).is_empty(), "{safe}");
        }
        assert_eq!(
            describe_parts(&unsafe_parts("G# major?")),
            "#, a space and ?"
        );
        assert_eq!(describe_parts(&unsafe_parts("Pear tart")), "a space");
    }

    #[test]
    fn suggests_an_obvious_name() {
        let suggest = |name: &str| url_safe_name(name);
        assert_eq!(suggest("Pear tart").as_deref(), Some("Pear-tart"));
        assert_eq!(
            suggest("Fruit / Pear  tart").as_deref(),
            Some("Fruit/Pear-tart")
        );
        assert_eq!(suggest("A - B").as_deref(), Some("A-B"));
        assert_eq!(
            suggest("Music/Note/4/G#").as_deref(),
            Some("Music/Note/4/G-sharp")
        );
        assert_eq!(suggest("C# notes").as_deref(), Some("C-sharp-notes"));
        assert_eq!(
            suggest("Q/Can I record here?").as_deref(),
            Some("Q/Can-I-record-here")
        );
        assert_eq!(suggest("Ref: Foo").as_deref(), Some("Ref-Foo"));
        assert_eq!(suggest("Say \"hi\"").as_deref(), Some("Say-hi"));
        assert_eq!(
            suggest("Link a Page, Follow It").as_deref(),
            Some("Link-a-Page-Follow-It")
        );
        assert_eq!(
            suggest("Rock 'n' Roll (live)!").as_deref(),
            Some("Rock-n-Roll-live")
        );
        assert_eq!(suggest("Pear-tart"), None);
        // No obvious spelling.
        for name in [
            "Plan *draft*",
            "Issue #12",
            "H#",
            "At 12:30",
            "a|b",
            "Fruit/?",
            "Q&A",
            "50%",
        ] {
            assert_eq!(suggest(name), None, "{name}");
        }
    }
}
