//! Logseq 0.10.15's page items in the live view's More menu: the page's state that labels
//! them, the `public::` edit that Make public and Make private send through the edit route,
//! and the items that act through the editor holding the page, Add to favorites, Delete page
//! and the two that open the page's file or folder.
//! https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page_menu.cljs#L60-L175

use std::path::Path;

use serde_json::{Value, json};

use super::blocks::property;
use crate::features::commands;
use crate::server::Hub;

/// The request that asks the editor holding a page to add it to the favorites or take it out,
/// as `mod+shift+f` does in Logseq: lsg's Neovim plugin runs its `lsg.toggleFavorite`, which
/// saves `logseq/config.edn` after the edit, as Logseq writes the file at once.
pub(crate) const FAVORITE_REQUEST: &str = "lsg/favorite";

/// The request that asks the editor holding a page to delete it, once the person said Yes in
/// the browser: lsg's Neovim plugin runs its `lsg.deletePage` and closes the page's buffer.
pub(crate) const DELETE_REQUEST: &str = "lsg/deletePage";

/// An item of the page menu that acts through the editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PageItem {
    /// Add to favorites or Unfavorite.
    Favorite,
    /// Delete page.
    Delete,
    /// Open with default app.
    OpenFile,
    /// Open in directory.
    OpenFolder,
}

impl PageItem {
    pub(crate) fn from_word(word: &str) -> Option<Self> {
        match word {
            "favorite" => Some(Self::Favorite),
            "delete" => Some(Self::Delete),
            "open-file" => Some(Self::OpenFile),
            "open-folder" => Some(Self::OpenFolder),
            _ => None,
        }
    }
}

/// The lines of a page's leading properties, from `start` up to `end`, and whether they sit in
/// a first bullet, `- key:: value`, rather than bare at the top of the file. `lsg` reads both
/// as the page's pre-block.
struct Leading {
    start: usize,
    end: usize,
    bullet: bool,
}

fn leading(lines: &[&str]) -> Option<Leading> {
    let start = lines.iter().position(|line| !line.trim().is_empty())?;
    let first = lines[start];
    if let Some(rest) = first.strip_prefix("- ") {
        if !property(rest.trim_start()) {
            return None;
        }
        // The bullet's own lines: indented lines up to a blank line, a child or the next block.
        let own = lines[start + 1..]
            .iter()
            .take_while(|line| {
                line.starts_with(char::is_whitespace)
                    && !line.trim().is_empty()
                    && !line.trim_start().starts_with("- ")
            })
            .count();
        let all_properties = lines[start + 1..start + 1 + own]
            .iter()
            .all(|line| property(line.trim_start()));
        all_properties.then_some(Leading {
            start,
            end: start + 1 + own,
            bullet: true,
        })
    } else if property(first) {
        let count = lines[start..]
            .iter()
            .take_while(|line| property(line.trim_start()))
            .count();
        Some(Leading {
            start,
            end: start + count,
            bullet: false,
        })
    } else {
        None
    }
}

/// The key and value of a property line of the leading properties, past a bullet.
fn key_value(line: &str) -> Option<(&str, &str)> {
    let line = line.trim_start();
    let line = line.strip_prefix("- ").unwrap_or(line);
    line.split_once("::")
}

/// The line of the first `public::` among the leading properties.
fn public_line(lines: &[&str], at: &Leading) -> Option<usize> {
    (at.start..at.end).find(|&index| {
        key_value(lines[index]).is_some_and(|(key, _)| key.trim().eq_ignore_ascii_case("public"))
    })
}

/// Whether the page `text` sets `public:: true` in its leading properties, as Logseq's page
/// menu reads `(true? (:public properties))` to choose between Make public and Make private.
pub(crate) fn is_public(text: &str) -> bool {
    let lines: Vec<&str> = text.split('\n').collect();
    leading(&lines)
        .and_then(|at| public_line(&lines, &at))
        .and_then(|index| key_value(lines[index]))
        .is_some_and(|(_, value)| value.trim() == "true")
}

/// The page `text` with `public::` set to `public`, as Logseq's `update-public-attribute!`
/// writes it through `add-property!`: the first `public::` line of the leading properties
/// takes the value, or a new line goes first among them, or, with no leading properties, a
/// new bare properties line goes above the outline.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/page_property.cljs#L10-L31
pub(crate) fn with_public(text: &str, public: bool) -> String {
    let value = if public { "true" } else { "false" };
    let lines: Vec<&str> = text.split('\n').collect();
    let mut new: Vec<String> = lines.iter().map(|line| (*line).to_owned()).collect();
    match leading(&lines) {
        Some(at) => match public_line(&lines, &at) {
            Some(index) => {
                let line = lines[index];
                let key_end = line.find("::").unwrap_or(line.len());
                new[index] = format!("{}:: {value}", &line[..key_end]);
            }
            None if at.bullet => {
                let first = lines[at.start]
                    .strip_prefix("- ")
                    .unwrap_or_default()
                    .trim_start();
                let indent = lines
                    .get(at.start + 1)
                    .filter(|_| at.start + 1 < at.end)
                    .map_or("  ", |line| &line[..line.len() - line.trim_start().len()]);
                new[at.start] = format!("- public:: {value}");
                new.insert(at.start + 1, format!("{indent}{first}"));
            }
            None => new.insert(at.start, format!("public:: {value}")),
        },
        None => new.insert(0, format!("public:: {value}")),
    }
    new.join("\n")
}

/// The editor session and URI of the buffer that holds the page at `path`, as the view last
/// drew it.
pub(super) fn holder(hub: &Hub, path: &Path) -> Option<(u32, String)> {
    let live = hub.shared.live.as_ref()?;
    let (session, uri, _) = live.pages.get(path)?.from.clone()?;
    hub.sessions
        .contains_key(&session)
        .then_some((session, uri))
}

/// The page's state that labels the page items: its `name`, whether it is a `favorite`,
/// whether it is `public`, whether it is a `journal`, whose title the view doesn't let a
/// person edit, and the `graph`, the name of the garden's folder, which Copy page
/// URL puts in Logseq's address. `closed` when no editor holds the page.
pub(crate) fn state(hub: &mut Hub, path: &Path) -> Value {
    let Some((session, uri)) = holder(hub, path) else {
        return json!({ "result": "closed" });
    };
    hub.view(session, |server| {
        let Some(text) = server.session.buffers.get(&uri).cloned() else {
            return json!({ "result": "closed" });
        };
        let Some((name, journal)) = server
            .shared
            .index
            .document(path)
            .and_then(|document| Some((document.title.clone()?, document.journal.is_some())))
        else {
            return json!({ "result": "closed" });
        };
        let favorite = commands::config_text(server)
            .is_ok_and(|(config, _)| commands::is_favorite(&config, &name));
        let graph = server
            .session
            .paths
            .root()
            .file_name()
            .map(|name| name.to_string_lossy().into_owned());
        json!({
            "result": "landed",
            "name": name,
            "favorite": favorite,
            "public": is_public(&text),
            "graph": graph,
            "journal": journal,
        })
    })
}

/// Run `item` on the page at `path` through the editor that holds it. `closed` when no editor
/// holds the page, `refused` when the request could not be made, and `no-open` when the editor
/// does not open documents. Add to favorites and Delete page ask the editor and answer at
/// once, as a zoom does.
pub(crate) fn run(hub: &mut Hub, path: &Path, item: PageItem) -> Value {
    let Some((session, uri)) = holder(hub, path) else {
        return json!({ "result": "closed" });
    };
    hub.view(session, |server| match item {
        PageItem::Favorite | PageItem::Delete => {
            let request = if item == PageItem::Favorite {
                FAVORITE_REQUEST
            } else {
                DELETE_REQUEST
            };
            server.request_raw(request, json!({ "textDocument": { "uri": uri } }));
            json!({ "result": "landed" })
        }
        PageItem::OpenFile | PageItem::OpenFolder => {
            let target = if item == PageItem::OpenFile {
                path
            } else {
                path.parent().unwrap_or(Path::new(""))
            };
            match commands::open_externally(server, target) {
                Ok(true) => json!({ "result": "landed" }),
                Ok(false) => json!({ "result": "no-open" }),
                Err(_) => json!({ "result": "refused" }),
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::{is_public, with_public};

    #[test]
    fn make_public_on_a_page_with_no_properties() {
        assert_eq!(with_public("- a\n", true), "public:: true\n- a\n");
        assert!(!is_public("- a\n"));
    }

    #[test]
    fn make_private_on_a_public_page() {
        let text = "alias:: P\npublic:: true\n\n- a\n";
        assert!(is_public(text));
        assert_eq!(
            with_public(text, false),
            "alias:: P\npublic:: false\n\n- a\n"
        );
        assert!(!is_public(&with_public(text, false)));
    }

    #[test]
    fn make_public_with_properties_in_a_first_bullet() {
        assert_eq!(
            with_public("- alias:: P\n  tags:: fruit\n- a\n", true),
            "- public:: true\n  alias:: P\n  tags:: fruit\n- a\n"
        );
    }

    #[test]
    fn a_new_public_line_goes_first_among_bare_properties() {
        assert_eq!(
            with_public("alias:: P\n\n- a\n", true),
            "public:: true\nalias:: P\n\n- a\n"
        );
    }

    #[test]
    fn the_key_keeps_its_letter_case_and_a_first_bullet_line_keeps_its_bullet() {
        assert_eq!(
            with_public("- Public:: false\n- a\n", true),
            "- Public:: true\n- a\n"
        );
        assert!(is_public("- Public:: true\n- a\n"));
    }

    #[test]
    fn a_first_bullet_with_text_is_no_pre_block() {
        assert_eq!(
            with_public("- a\n  public:: true\n", false),
            "public:: false\n- a\n  public:: true\n"
        );
        assert!(!is_public("- a\n  public:: true\n"));
        assert!(!is_public("- alias:: P\n  some text\n"));
    }

    #[test]
    fn an_empty_page_gets_one_line() {
        assert_eq!(with_public("", true), "public:: true\n");
    }
}
