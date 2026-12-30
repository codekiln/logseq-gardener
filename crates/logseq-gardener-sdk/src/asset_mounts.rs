//! The garden's `asset-mounts.toml`: folders under `assets/` whose files live in remote
//! storage, each with the public URL that serves them.
//!
//! A mount's files are not on disk; a tool such as DVC leaves a pointer file beside each one.
//! The garden's site build replaces a mount's folder with its `public` URL, and `lsg` reads
//! the same file to find a recording that is not on disk. Only each mount's `path` and
//! `public` are read; other keys, such as `bucket` and `dvc`, are ignored. The schema is
//! described on [Asset/Mount](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Asset___Mount.md).
//!
//! ```
//! use std::path::Path;
//! use logseq_gardener_sdk::asset_mounts::{parse, public_url};
//!
//! let mounts = parse("[mounts.garden]\npath = \"assets/.remote/garden\"\npublic = \"https://example.com/garden\"\n").unwrap();
//! assert_eq!(
//!     public_url(&mounts, Path::new("assets/.remote/garden/full.mp3")).as_deref(),
//!     Some("https://example.com/garden/full.mp3")
//! );
//! ```
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

/// The file at the garden's root that declares its mounts.
pub const MOUNTS_FILE: &str = "asset-mounts.toml";

/// One mount: a folder relative to the garden root, and the URL that serves its files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mount {
    /// The mount's name, the key after `mounts.`.
    pub name: String,
    /// The folder relative to the garden root, such as `assets/.remote/garden`.
    pub path: PathBuf,
    /// The URL a file's path inside the mount is appended to, when the files are public.
    pub public: Option<String>,
}

#[derive(Deserialize)]
struct File {
    #[serde(default)]
    mounts: BTreeMap<String, Entry>,
}

#[derive(Deserialize)]
struct Entry {
    path: String,
    public: Option<String>,
}

/// Read the mounts that the text of an `asset-mounts.toml` declares.
///
/// # Errors
///
/// Text that is not TOML, or a mount without a `path`.
pub fn parse(text: &str) -> Result<Vec<Mount>, String> {
    let file: File = toml::from_str(text).map_err(|error| format!("{MOUNTS_FILE}: {error}"))?;
    Ok(file
        .mounts
        .into_iter()
        .map(|(name, entry)| Mount {
            name,
            path: normalize(Path::new(&entry.path)),
            public: entry.public.filter(|public| !public.trim().is_empty()),
        })
        .collect())
}

/// Read the garden's `asset-mounts.toml`. A garden without the file has no mounts.
///
/// # Errors
///
/// A file that exists and can't be read or parsed.
pub fn read(root: &Path) -> Result<Vec<Mount>, String> {
    match std::fs::read_to_string(root.join(MOUNTS_FILE)) {
        Ok(text) => parse(&text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(format!("{MOUNTS_FILE}: {error}")),
    }
}

/// The public URL of `path`, relative to the garden root, when it lies inside a mount that
/// has a `public` URL: that URL, `/`, and the rest of the path inside the mount.
#[must_use]
pub fn public_url(mounts: &[Mount], path: &Path) -> Option<String> {
    mounts.iter().find_map(|mount| {
        let public = mount.public.as_deref()?;
        let rest = path.strip_prefix(&mount.path).ok()?;
        if rest.as_os_str().is_empty() {
            return None;
        }
        let rest: Vec<String> = rest
            .components()
            .map(|part| part.as_os_str().to_string_lossy().into_owned())
            .collect();
        Some(format!(
            "{}/{}",
            public.trim_end_matches('/'),
            rest.join("/")
        ))
    })
}

/// A path with `.` removed and each `..` taken back, without reading the file system.
#[must_use]
pub fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "# Schema: Asset/Mount\n\n[mounts.logseq-encode-garden]\npath   = \"assets/.remote/logseq-encode-garden\"\nbucket = \"logseq-encode-garden\"\ndvc    = \"garden\"\npublic = \"https://s3.us-east-005.backblazeb2.com/logseq-encode-garden\"\n\n[mounts.private]\npath = \"assets/.remote/private\"\n";

    #[test]
    fn reads_path_and_public_and_ignores_other_keys() {
        let mounts = parse(FILE).unwrap();
        assert_eq!(mounts.len(), 2);
        assert_eq!(mounts[0].name, "logseq-encode-garden");
        assert_eq!(
            mounts[0].path,
            Path::new("assets/.remote/logseq-encode-garden")
        );
        assert_eq!(mounts[1].public, None);
    }

    #[test]
    fn public_url_of_a_file_inside_a_mount() {
        let mounts = parse(FILE).unwrap();
        assert_eq!(
            public_url(
                &mounts,
                Path::new("assets/.remote/logseq-encode-garden/GitP___A___Session___26___11___01-Sun___Asset___Audio___Full.mp3")
            )
            .as_deref(),
            Some("https://s3.us-east-005.backblazeb2.com/logseq-encode-garden/GitP___A___Session___26___11___01-Sun___Asset___Audio___Full.mp3")
        );
    }

    #[test]
    fn no_url_outside_a_mount_or_without_public() {
        let mounts = parse(FILE).unwrap();
        assert_eq!(public_url(&mounts, Path::new("assets/full.mp3")), None);
        assert_eq!(
            public_url(&mounts, Path::new("assets/.remote/private/a.mp3")),
            None
        );
        assert_eq!(
            public_url(
                &mounts,
                Path::new("assets/.remote/logseq-encode-garden-2/a.mp3")
            ),
            None
        );
    }

    #[test]
    fn missing_file_means_no_mounts_and_bad_toml_is_an_error() {
        let root = std::env::temp_dir().join("lsg-no-mounts-here-for-sure");
        assert_eq!(read(&root).unwrap(), Vec::new());
        assert!(parse("[mounts.a]\npublic = 1\n").is_err());
    }

    #[test]
    fn normalizes_parent_folders() {
        assert_eq!(
            normalize(Path::new("pages/../assets/./a.mp3")),
            Path::new("assets/a.mp3")
        );
    }
}
