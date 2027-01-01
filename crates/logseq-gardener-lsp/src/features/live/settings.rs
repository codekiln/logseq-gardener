//! Plugin settings for the live view: the file Logseq 0.10.15 keeps for each plugin,
//! `~/.logseq/settings/<plugin id>.json`. The browser host reads a file's text with a tag,
//! merges an update itself, as Logseq does, and sends new text with the tag it read; the
//! server writes the text only while the file still has that tag, so no update overwrites
//! another it didn't see. lsg/Ref/Plugin-Host-API documents the host calls.

use std::collections::BTreeSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use logseq_gardener_sdk::garden_settings::read_live_plugins;
use logseq_gardener_sdk::plugins::read_manifest;
use serde_json::{Value, json};

/// The tag of a file that doesn't exist.
const MISSING: &str = "none";

/// How often a waiting request checks the files.
const CHECK_EVERY: Duration = Duration::from_millis(250);

/// How long a waiting request waits for a change before it answers with none.
pub(crate) const WAIT: Duration = Duration::from_secs(25);

/// Keeps one write at a time, so the tag check and the write happen together.
static WRITING: Mutex<()> = Mutex::new(());

/// The folder Logseq keeps plugin settings in: `.logseq/settings` in the home folder.
fn folder() -> Option<PathBuf> {
    std::env::home_dir().map(|home| home.join(".logseq").join("settings"))
}

/// The ids of the plugins `:lsg/live-plugins` lists in the garden at `root`. A manifest that
/// can't be read gives no id.
pub(crate) fn garden_ids(root: &Path) -> BTreeSet<String> {
    read_live_plugins(root)
        .unwrap_or_default()
        .iter()
        .filter_map(|path| read_manifest(path).ok())
        .map(|manifest| manifest.id)
        .collect()
}

/// Whether `id` can name a file: a manifest id is lower-case letters, digits and hyphens.
fn safe(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn file(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.json"))
}

/// A hash of `bytes` that changes when the file's bytes do.
fn tag_of(bytes: &[u8]) -> String {
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// The text of a plugin's settings file and its tag; a missing file has no text and the tag
/// `none`.
fn read(dir: &Path, id: &str) -> (Option<String>, String) {
    match std::fs::read(file(dir, id)) {
        Ok(bytes) => {
            let tag = tag_of(&bytes);
            (Some(String::from_utf8_lossy(&bytes).into_owned()), tag)
        }
        Err(_) => (None, MISSING.to_owned()),
    }
}

/// The answer for `ids`: each id's text and tag.
fn answer(dir: &Path, ids: &[String]) -> Value {
    let settings: serde_json::Map<String, Value> = ids
        .iter()
        .map(|id| {
            let (text, tag) = read(dir, id);
            (id.clone(), json!({ "text": text, "tag": tag }))
        })
        .collect();
    json!({ "settings": settings })
}

/// Why a write of `id` can't be done, or `None` when the garden lists it.
pub(crate) fn refusal(id: &str, allowed: &BTreeSet<String>) -> Option<&'static str> {
    (!safe(id) || !allowed.contains(id)).then_some("a plugin :lsg/live-plugins doesn't list")
}

/// The ids in `ids` the garden lists, with their tags from `tags` when it has one for each.
/// The host asks for every plugin it loads, and a first-party plugin keeps no settings, so an
/// id the garden doesn't list is left out of the answer instead of refused.
pub(crate) fn listed(
    ids: &[String],
    tags: Option<&[String]>,
    allowed: &BTreeSet<String>,
) -> (Vec<String>, Option<Vec<String>>) {
    let tags = tags.filter(|tags| tags.len() == ids.len());
    let keep: Vec<usize> = (0..ids.len())
        .filter(|&at| safe(&ids[at]) && allowed.contains(&ids[at]))
        .collect();
    (
        keep.iter().map(|&at| ids[at].clone()).collect(),
        tags.map(|tags| keep.iter().map(|&at| tags[at].clone()).collect()),
    )
}

/// The text and tag of each id's file. With `tags`, one for each id, waits until a file's tag
/// differs from its tag in `tags`, or until [`WAIT`] passes, and then answers.
pub(crate) fn get(ids: &[String], tags: Option<&[String]>) -> Value {
    let Some(dir) = folder() else {
        return json!({ "settings": {} });
    };
    get_in(&dir, ids, tags, WAIT)
}

fn get_in(dir: &Path, ids: &[String], tags: Option<&[String]>, wait: Duration) -> Value {
    if let Some(tags) = tags.filter(|_| !ids.is_empty()) {
        let started = Instant::now();
        while started.elapsed() < wait
            && ids
                .iter()
                .zip(tags)
                .all(|(id, tag)| read(dir, id).1 == *tag)
        {
            std::thread::sleep(CHECK_EVERY);
        }
    }
    answer(dir, ids)
}

/// Write `text` as plugin `id`'s settings when the file still has `tag`. Answers `saved` with
/// the new tag, `changed` with the file's text and tag when another change came first, or
/// `unreadable` when `text` holds no JSON object.
pub(crate) fn put(id: &str, tag: &str, text: &str) -> Value {
    let Some(dir) = folder() else {
        return json!({ "result": "refused" });
    };
    put_in(&dir, id, tag, text)
}

fn put_in(dir: &Path, id: &str, tag: &str, text: &str) -> Value {
    if !matches!(serde_json::from_str::<Value>(text), Ok(Value::Object(_))) {
        return json!({ "result": "unreadable" });
    }
    let _writing = WRITING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Err(error) = std::fs::create_dir_all(dir) {
        eprintln!("lsg lsp: can't write the settings of plugin {id}: {error}");
        return json!({ "result": "refused" });
    }
    // Another `lsg lsp`, serving another Neovim, may write the same file: a lock file in the
    // folder keeps the tag check and the write together across processes too.
    let lock = std::fs::File::create(dir.join(".lsg-settings.lock"));
    let _locked = lock.as_ref().map(std::fs::File::lock);
    let (now, current) = read(dir, id);
    if current != tag {
        return json!({ "result": "changed", "text": now, "tag": current });
    }
    // A file that links elsewhere, such as into a dotfiles repository, is written where it
    // links, so the link stays.
    let target = std::fs::canonicalize(file(dir, id)).unwrap_or_else(|_| file(dir, id));
    let written = (|| {
        let folder = target.parent().unwrap_or(dir);
        // Write beside the file and rename, so Logseq never reads half a file.
        let temporary = folder.join(format!(".{id}.json.lsg-{}", std::process::id()));
        std::fs::write(&temporary, text)?;
        if let Ok(metadata) = std::fs::metadata(&target) {
            std::fs::set_permissions(&temporary, metadata.permissions())?;
        }
        std::fs::rename(&temporary, &target)
    })();
    match written {
        Ok(()) => json!({ "result": "saved", "tag": tag_of(text.as_bytes()) }),
        Err(error) => {
            eprintln!("lsg lsp: can't write the settings of plugin {id}: {error}");
            json!({ "result": "refused" })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("lsg-settings-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_missing_file_has_no_text_and_the_tag_none() {
        let dir = dir("missing");
        let answer = get_in(&dir, &["kanban".to_owned()], None, WAIT);
        assert_eq!(
            answer["settings"]["kanban"],
            json!({ "text": null, "tag": "none" })
        );
        assert!(!dir.exists());
    }

    #[test]
    fn a_write_over_the_tag_read_lands_and_a_write_over_an_older_one_does_not() {
        let dir = dir("write");
        let first = put_in(&dir, "kanban", MISSING, "{\n  \"tag\": \"board\"\n}");
        assert_eq!(first["result"], "saved");
        let tag = first["tag"].as_str().unwrap().to_owned();
        assert_eq!(
            std::fs::read_to_string(dir.join("kanban.json")).unwrap(),
            "{\n  \"tag\": \"board\"\n}"
        );
        let late = put_in(&dir, "kanban", MISSING, "{}");
        assert_eq!(late["result"], "changed");
        assert_eq!(late["tag"], tag.as_str());
        assert_eq!(late["text"], "{\n  \"tag\": \"board\"\n}");
        assert_eq!(
            put_in(&dir, "kanban", &tag, "{\"b\": 1}")["result"],
            "saved"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn text_that_holds_no_json_object_is_not_written() {
        let dir = dir("unreadable");
        for text in ["[1]", "not json", "3"] {
            assert_eq!(
                put_in(&dir, "kanban", MISSING, text)["result"],
                "unreadable"
            );
        }
        assert!(!dir.join("kanban.json").exists());
    }

    #[test]
    fn a_wait_answers_at_once_when_a_tag_already_differs() {
        let dir = dir("wait");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("kanban.json"), "{}").unwrap();
        let ids = ["kanban".to_owned()];
        // The tag the browser knows is the missing file's, so the change is already there.
        let answer = get_in(
            &dir,
            &ids,
            Some(&[MISSING.to_owned()]),
            Duration::from_secs(60),
        );
        assert_eq!(answer["settings"]["kanban"]["text"], "{}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn only_ids_the_garden_lists_are_served() {
        let allowed: BTreeSet<String> = ["kanban".to_owned()].into();
        assert_eq!(refusal("kanban", &allowed), None);
        assert!(refusal("other", &allowed).is_some());
        assert!(refusal("../kanban", &allowed).is_some());
        let ids = ["other".to_owned(), "kanban".to_owned()];
        let tags = ["a".to_owned(), "b".to_owned()];
        assert_eq!(
            listed(&ids, Some(&tags), &allowed),
            (vec!["kanban".to_owned()], Some(vec!["b".to_owned()]))
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_linked_file_is_written_where_it_links() {
        let dir = dir("link");
        let elsewhere = dir.join("dotfiles");
        std::fs::create_dir_all(&elsewhere).unwrap();
        std::fs::write(elsewhere.join("kanban.json"), "{}").unwrap();
        std::os::unix::fs::symlink(elsewhere.join("kanban.json"), dir.join("kanban.json")).unwrap();
        let tag = read(&dir, "kanban").1;
        assert_eq!(
            put_in(&dir, "kanban", &tag, "{\"a\": 1}")["result"],
            "saved"
        );
        assert!(
            dir.join("kanban.json")
                .symlink_metadata()
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(
            std::fs::read_to_string(elsewhere.join("kanban.json")).unwrap(),
            "{\"a\": 1}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
