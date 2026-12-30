//! `SiteOptions::source_anchors` marks every block of a page's own outline with its bullet's
//! byte offset, in a prepared page and in a page rendered from new text, and is off by default.

use std::fs;
use std::path::{Path, PathBuf};

use logseq_gardener_sdk::page_titles::FilenameFormat;
use logseq_gardener_sdk::publishing::NamespaceSelection;
use logseq_gardener_sdk::site::{PageUrls, SiteOptions, preview_site};

const TEXT: &str = "- first\n\t- child\n- second\n  continued\n- third\n";

fn garden(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("lsg-anchors-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("logseq")).unwrap();
    fs::create_dir_all(root.join("pages")).unwrap();
    fs::write(
        root.join("logseq/config.edn"),
        "{:file/name-format :triple-lowbar}\n",
    )
    .unwrap();
    fs::write(root.join("pages/Fruit.md"), TEXT).unwrap();
    root
}

/// The page of `pages/Fruit.md` prepared with `anchors`, and the page rendered from `edited`.
fn pages(name: &str, anchors: bool, edited: &str) -> (String, String) {
    let root = garden(name);
    let options = SiteOptions {
        journals: true,
        page_urls: PageUrls::Readable,
        every_page: true,
        source_anchors: anchors,
        ..SiteOptions::default()
    };
    let selection = NamespaceSelection::new(&[], &[]).unwrap().including_all();
    let mut pages = None;
    preview_site(
        &root,
        FilenameFormat::TripleLowbar,
        &selection,
        &options,
        &mut |site| {
            let source = Path::new("pages/Fruit.md");
            let route = site.route(source).unwrap().to_owned();
            let prepared = String::from_utf8(site.get(&route).unwrap()).unwrap();
            let rendered = String::from_utf8(site.render_text(source, edited).unwrap()).unwrap();
            pages = Some((prepared, rendered));
        },
    )
    .unwrap();
    let _ = fs::remove_dir_all(&root);
    pages.unwrap()
}

fn anchors(html: &str) -> Vec<usize> {
    html.match_indices("id=\"source-block-")
        .map(|(at, found)| {
            let rest = &html[at + found.len()..];
            rest[..rest.find('"').unwrap()].parse().unwrap()
        })
        .collect()
}

#[test]
fn every_block_carries_its_offset() {
    let edited = format!("- zero\n{TEXT}");
    let (prepared, rendered) = pages("on", true, &edited);
    assert_eq!(anchors(&prepared), vec![0, 8, 17, 38]);
    assert_eq!(anchors(&rendered), vec![0, 7, 15, 24, 45]);
}

#[test]
fn off_by_default() {
    let (prepared, rendered) = pages("off", false, TEXT);
    assert!(anchors(&prepared).is_empty(), "{prepared}");
    assert!(anchors(&rendered).is_empty(), "{rendered}");
}
