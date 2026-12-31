//! The local views link the garden's `logseq/custom.css` after `lsg`'s own styles, as
//! Logseq 0.10.15 does, by a name that changes with the file's contents. Publishing links it
//! only when it is given as `--stylesheet`.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use logseq_gardener_sdk::page_titles::FilenameFormat;
use logseq_gardener_sdk::publishing::NamespaceSelection;
use logseq_gardener_sdk::site::serving::local_options;
use logseq_gardener_sdk::site::{SiteError, SiteOptions, preview_site, publish_site_with_options};

static NEXT_GARDEN: AtomicUsize = AtomicUsize::new(0);

/// A small garden in its own folder, removed when the test ends.
struct Garden(PathBuf);

impl Garden {
    fn new() -> Self {
        let garden = Self(std::env::temp_dir().join(format!(
            "lsg-garden-stylesheet-{}-{}",
            std::process::id(),
            NEXT_GARDEN.fetch_add(1, Ordering::Relaxed)
        )));
        garden.write(
            "logseq/config.edn",
            "{:file/name-format :triple-lowbar :publishing/all-pages-public? true}\n",
        );
        garden.write("pages/Apple.md", "- DONE Pick apples\n");
        garden
    }

    fn write(&self, relative: &str, contents: &str) {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    /// The page `Apple/` and the file at `custom.css`, as the local views serve them.
    fn preview(&self) -> Result<(String, Option<Vec<u8>>), SiteError> {
        let selection = NamespaceSelection::new(&[], &[]).unwrap().including_all();
        let options = SiteOptions {
            layout_cache: None,
            ..local_options()
        };
        let mut served = None;
        preview_site(
            &self.0,
            FilenameFormat::TripleLowbar,
            &selection,
            &options,
            &mut |site| {
                let page = String::from_utf8(site.get("Apple/").expect("the page")).unwrap();
                served = Some((page, site.get("custom.css")));
            },
        )?;
        Ok(served.expect("the preview served"))
    }
}

impl Drop for Garden {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The `custom.css` link in `page`, as `href` gives it.
fn custom_link(page: &str) -> Option<&str> {
    let start = page.find("href=\"custom.css")? + "href=\"".len();
    let end = start + page[start..].find('"')?;
    Some(&page[start..end])
}

#[test]
fn local_views_link_the_gardens_custom_css_after_lsgs_styles() {
    let garden = Garden::new();
    let css = ".done { text-decoration: none }\n";
    garden.write("logseq/custom.css", css);
    let (page, served) = garden.preview().unwrap();
    let link = custom_link(&page).expect("a custom.css link");
    assert!(link.starts_with("custom.css?v="), "{link}");
    assert!(page.contains(&format!(
        "<link rel=\"stylesheet\" href=\"lsg-site.css\"><link rel=\"stylesheet\" href=\"{link}\">"
    )));
    assert_eq!(served.as_deref(), Some(css.as_bytes()));

    // A changed file changes the link, so the browser fetches it again.
    garden.write("logseq/custom.css", ".done { opacity: 1 }\n");
    let (changed, _) = garden.preview().unwrap();
    let new_link = custom_link(&changed).expect("a custom.css link");
    assert_ne!(new_link, link);
}

#[test]
fn a_missing_or_empty_custom_css_adds_no_link() {
    let garden = Garden::new();
    let (page, served) = garden.preview().unwrap();
    assert_eq!(custom_link(&page), None);
    assert_eq!(served, None);
    garden.write("logseq/custom.css", "");
    let (page, _) = garden.preview().unwrap();
    assert_eq!(custom_link(&page), None);
}

#[test]
fn a_given_stylesheet_takes_the_gardens_place() {
    let garden = Garden::new();
    garden.write("logseq/custom.css", ".garden {}\n");
    garden.write("given.css", ".given {}\n");
    let selection = NamespaceSelection::new(&[], &[]).unwrap().including_all();
    let options = SiteOptions {
        layout_cache: None,
        stylesheet: Some(garden.0.join("given.css").canonicalize().unwrap()),
        ..local_options()
    };
    let mut served = None;
    preview_site(
        &garden.0,
        FilenameFormat::TripleLowbar,
        &selection,
        &options,
        &mut |site| {
            let page = String::from_utf8(site.get("Apple/").unwrap()).unwrap();
            served = Some((page, site.get("custom.css")));
        },
    )
    .unwrap();
    let (page, css) = served.unwrap();
    assert_eq!(custom_link(&page), Some("custom.css"));
    assert_eq!(css.as_deref(), Some(".given {}\n".as_bytes()));
}

#[test]
fn publishing_leaves_the_gardens_custom_css_out() {
    let garden = Garden::new();
    garden.write("logseq/custom.css", ".done { text-decoration: none }\n");
    let output = garden.0.with_extension("site");
    let selection = NamespaceSelection::new(&[], &[]).unwrap().including_all();
    publish_site_with_options(
        &garden.0,
        &output,
        FilenameFormat::TripleLowbar,
        &selection,
        &SiteOptions::default(),
    )
    .unwrap();
    assert!(!output.join("custom.css").exists());
    let index = fs::read_to_string(output.join("index.html")).unwrap();
    let _ = fs::remove_dir_all(&output);
    assert_eq!(custom_link(&index), None);
}

#[cfg(unix)]
#[test]
fn a_linked_custom_css_stops_the_preparation() {
    let garden = Garden::new();
    garden.write("elsewhere.css", ".done {}\n");
    std::os::unix::fs::symlink(
        garden.0.join("elsewhere.css"),
        garden.0.join("logseq/custom.css"),
    )
    .unwrap();
    let error = garden.preview().unwrap_err();
    assert!(
        matches!(&error, SiteError::InvalidStylesheet { path, .. } if path.ends_with("logseq/custom.css")),
        "{error}"
    );
}

#[cfg(unix)]
#[test]
fn a_linked_logseq_folder_without_custom_css_still_prepares() {
    let garden = Garden::new();
    let real = garden.0.join("settings");
    fs::rename(garden.0.join("logseq"), &real).unwrap();
    std::os::unix::fs::symlink(&real, garden.0.join("logseq")).unwrap();
    let (page, served) = garden.preview().unwrap();
    assert_eq!(custom_link(&page), None);
    assert_eq!(served, None);
}
