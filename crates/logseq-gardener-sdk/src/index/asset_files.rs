//! The files beneath the garden's `assets/` folder, for completing a link or an image.
//!
//! The index holds no asset file. [`GardenIndex::asset_files`] reads the folder each time it
//! is asked, so a file that another program just wrote is there, and
//! [`GardenIndex::asset_candidates`] ranks the files against the text typed after `assets/`.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use super::completion::{Candidate, CandidateKind, higher, matched};
use super::occurrences::percent_decode;
use super::{ASSETS_DIRECTORY, GardenIndex};

/// The ending of the file DVC writes beside each file it tracks.
const DVC_ENDING: &str = ".dvc";

/// `path` as a link destination writes it: a space, a parenthesis and `%` as percent
/// escapes, which Logseq decodes when it reads the destination.
pub fn asset_destination(path: &str) -> String {
    let mut written = String::with_capacity(path.len());
    for c in path.chars() {
        match c {
            '(' | ')' | '%' => written.push_str(&format!("%{:02X}", u32::from(c))),
            c if c.is_whitespace() => {
                let mut bytes = [0; 4];
                for byte in c.encode_utf8(&mut bytes).bytes() {
                    written.push_str(&format!("%{byte:02X}"));
                }
            }
            c => written.push(c),
        }
    }
    written
}

impl GardenIndex {
    /// Every file beneath `assets/`, as its path from that folder with `/` between the
    /// names, in alphabetical order. A folder that a symlink supplies is read like any
    /// other. Files whose name starts with a dot and the `.dvc` files DVC writes are left
    /// out, as are names that are not UTF-8. A garden without the folder has no files.
    pub fn asset_files(&self) -> Vec<String> {
        let mut files = Vec::new();
        let mut seen = BTreeSet::new();
        let mut folders = vec![(self.root.join(ASSETS_DIRECTORY), String::new())];
        while let Some((folder, prefix)) = folders.pop() {
            // A folder reached twice, through a symlink that leads back, is read once.
            let real = fs::canonicalize(&folder).unwrap_or_else(|_| folder.clone());
            if !seen.insert(real) {
                continue;
            }
            let Ok(entries) = fs::read_dir(&folder) else {
                continue;
            };
            for entry in entries.flatten() {
                let Ok(name) = entry.file_name().into_string() else {
                    continue;
                };
                let path: PathBuf = entry.path();
                // The kind of what a symlink leads to.
                let Ok(metadata) = fs::metadata(&path) else {
                    continue;
                };
                if metadata.is_dir() {
                    folders.push((path, format!("{prefix}{name}/")));
                } else if !(name.starts_with('.') || name.ends_with(DVC_ENDING)) {
                    files.push(format!("{prefix}{name}"));
                }
            }
        }
        files.sort_unstable();
        files
    }

    /// The asset files whose path matches the text typed after `assets/`, best first, and
    /// at most `keep` of them. A path equal to the typed text comes first, then the paths
    /// that start with it, then the other fuzzy matches, without regard to letter case.
    /// Percent escapes in the typed text are decoded first. A candidate inserts the path as
    /// a destination writes it, followed by the `)` that closes the link.
    pub(super) fn asset_candidates(&self, typed: &str, keep: usize) -> Vec<Candidate> {
        let decoded = percent_decode(typed);
        let query = decoded.as_deref().unwrap_or(typed).to_lowercase();
        let files = self.asset_files();
        let mut found: Vec<(u8, f64, &str)> = files
            .iter()
            .filter_map(|file| {
                let (bucket, score) = matched(&query, &file.to_lowercase())?;
                Some((bucket, score, file.as_str()))
            })
            .collect();
        found.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| higher(a.1, b.1))
                .then_with(|| a.2.cmp(b.2))
        });
        found.truncate(keep);
        found
            .into_iter()
            .map(|(_, _, file)| {
                let written = asset_destination(file);
                Candidate {
                    kind: CandidateKind::AssetFile,
                    label: file.to_owned(),
                    insert: format!("{written})"),
                    filter: written,
                    day: None,
                    page: None,
                    uses: None,
                    write_id: None,
                    cursor: None,
                    block_edits: Vec::new(),
                    block_text: None,
                    second_stop: None,
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use crate::index::{CompletionKind, Completions, completion_context};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Garden(PathBuf);

    impl Drop for Garden {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn garden(files: &[&str]) -> (Garden, GardenIndex) {
        let root = std::env::temp_dir().join(format!(
            "lsg-asset-files-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let texts = [
            ("logseq/config.edn", "{:file/name-format :triple-lowbar}\n"),
            ("pages/Notes.md", "- Notes\n"),
        ];
        let files = files.iter().map(|file| (*file, "file"));
        for (path, text) in texts.into_iter().chain(files) {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let index = GardenIndex::load(&root).unwrap();
        (Garden(root), index)
    }

    fn complete(index: &GardenIndex, text: &str, limit: usize) -> Completions {
        let offset = text.find('|').unwrap();
        let context = completion_context(&text.replace('|', ""), offset).unwrap();
        assert_eq!(context.kind, CompletionKind::AssetFile);
        index.completions(&context, limit)
    }

    fn labels(completions: &Completions) -> Vec<&str> {
        completions
            .candidates
            .iter()
            .map(|candidate| candidate.label.as_str())
            .collect()
    }

    #[test]
    fn lists_the_files_beneath_assets_without_hidden_and_dvc_files() {
        let (garden, index) = garden(&[
            "assets/photo.png",
            "assets/Papers/paper one.pdf",
            "assets/.remote/music/take.mp3",
            "assets/big.wav.dvc",
            "assets/.gitignore",
            "pages/assets/elsewhere.png",
        ]);
        assert_eq!(
            index.asset_files(),
            [
                ".remote/music/take.mp3",
                "Papers/paper one.pdf",
                "photo.png"
            ]
        );
        // A file written after the index was loaded is there on the next question.
        fs::write(garden.0.join("assets/new.png"), "file").unwrap();
        assert!(index.asset_files().contains(&"new.png".to_owned()));
    }

    #[test]
    fn a_garden_without_the_folder_has_no_asset_files() {
        let (_garden, index) = garden(&[]);
        assert_eq!(index.asset_files(), Vec::<String>::new());
        let found = complete(&index, "- ![a](../assets/|", 100);
        assert_eq!(labels(&found), Vec::<&str>::new());
        assert!(!found.partial);
    }

    #[cfg(unix)]
    #[test]
    fn reads_a_folder_that_a_symlink_supplies_once() {
        let (garden, index) = garden(&["assets/photo.png", "mount/take.mp3"]);
        let assets = garden.0.join("assets");
        std::os::unix::fs::symlink(garden.0.join("mount"), assets.join("music")).unwrap();
        std::os::unix::fs::symlink(&assets, assets.join("again")).unwrap();
        assert_eq!(index.asset_files(), ["music/take.mp3", "photo.png"]);
    }

    #[test]
    fn ranks_an_exact_path_then_a_start_then_other_matches() {
        let (_garden, index) = garden(&[
            "assets/photo.png",
            "assets/photo.png.bak",
            "assets/Trip/photo.png",
            "assets/chart.svg",
        ]);
        assert_eq!(
            labels(&complete(&index, "- ![a](../assets/|", 100)),
            ["Trip/photo.png", "chart.svg", "photo.png", "photo.png.bak"]
        );
        assert_eq!(
            labels(&complete(&index, "- ![a](../assets/PHOTO.png|", 100)),
            ["photo.png", "photo.png.bak", "Trip/photo.png"]
        );
        assert_eq!(
            labels(&complete(&index, "- [a](assets/trip/|", 100)),
            ["Trip/photo.png"]
        );
        assert_eq!(
            labels(&complete(&index, "- [a](/assets/crt|", 100)),
            ["chart.svg"]
        );
    }

    #[test]
    fn writes_a_name_as_a_destination_and_closes_the_link() {
        let (_garden, index) = garden(&["assets/Papers/paper one (v2) 100%.pdf"]);
        // The typed text may spell the space as an escape.
        let found = complete(&index, "- [p](../assets/Papers/paper%20o|", 100);
        let candidate = &found.candidates[0];
        assert_eq!(candidate.kind, CandidateKind::AssetFile);
        assert_eq!(candidate.label, "Papers/paper one (v2) 100%.pdf");
        assert_eq!(
            candidate.insert,
            "Papers/paper%20one%20%28v2%29%20100%25.pdf)"
        );
        assert_eq!(
            candidate.filter,
            "Papers/paper%20one%20%28v2%29%20100%25.pdf"
        );
        assert_eq!(
            super::super::asset_file(&format!("../assets/{}", candidate.filter)),
            Some(PathBuf::from("assets/Papers/paper one (v2) 100%.pdf"))
        );
    }

    #[test]
    fn cuts_the_list_at_the_limit() {
        let files: Vec<String> = (0..8).map(|n| format!("assets/image_{n}.png")).collect();
        let files: Vec<&str> = files.iter().map(String::as_str).collect();
        let (_garden, index) = garden(&files);
        let found = complete(&index, "- ![a](../assets/image|", 3);
        assert_eq!(
            labels(&found),
            ["image_0.png", "image_1.png", "image_2.png"]
        );
        assert!(found.partial);
        assert!(!complete(&index, "- ![a](../assets/image|", 8).partial);
    }
}
