//! Time the parts of `lsg` a live web view would run after each edit, on a real garden:
//!
//! - loading the garden's index, which `lsg lsp` does once at start;
//! - replacing one page's text in the index, which `lsg lsp` does on every `didChange`;
//! - preparing the whole site, which `lsg preview` does after every save today;
//! - rendering one page of a prepared site with `lsg`'s real renderer;
//! - rendering one page of a prepared site from new text with `PreviewSite::render_text`, as a
//!   live view would after each keystroke, and checking it against a fresh preparation.
//!
//! Usage: `measure <garden> <page> [<page>…]`, each page relative to the garden root.
//! Prints one JSON object. The check writes each edited page into the garden and puts the
//! file back afterwards, so run it on a copy.

use std::path::{Path, PathBuf};
use std::time::Instant;

use logseq_gardener_sdk::garden_settings::GardenSettings;
use logseq_gardener_sdk::index::GardenIndex;
use logseq_gardener_sdk::publishing::NamespaceSelection;
use logseq_gardener_sdk::site::{PageUrls, SiteOptions, preview_site};
use serde_json::json;

fn ms(started: Instant) -> f64 {
    started.elapsed().as_secs_f64() * 1000.0
}

fn summary(mut samples: Vec<f64>) -> serde_json::Value {
    samples.sort_by(f64::total_cmp);
    let at = |q: f64| samples[((samples.len() - 1) as f64 * q).round() as usize];
    json!({"n": samples.len(), "median_ms": at(0.5), "p95_ms": at(0.95), "max_ms": at(1.0)})
}

/// The page's text with one letter typed at the end of its last line that holds no property,
/// as the prototype's keystroke test typed.
fn typed(text: &str) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    if let Some(line) = lines
        .iter_mut()
        .rev()
        .find(|line| !line.contains("::") && !line.trim().is_empty())
    {
        line.push('x');
    }
    lines.join("\n") + "\n"
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = PathBuf::from(&args[0]).canonicalize().expect("garden");
    let pages: Vec<PathBuf> = args[1..].iter().map(PathBuf::from).collect();

    let started = Instant::now();
    let mut index = GardenIndex::load(&root).expect("load the index");
    let load_ms = ms(started);
    let documents = index.len();

    // One keystroke at a time, as Neovim sends a change after each: append a letter to the
    // page's last line, then take it away again.
    let mut set_buffer = Vec::new();
    for page in &pages {
        let text = std::fs::read_to_string(root.join(page)).expect("page text");
        let mut samples = Vec::new();
        for i in 0..40 {
            let edited = if i % 2 == 0 {
                format!("{text}x")
            } else {
                text.clone()
            };
            let started = Instant::now();
            assert!(
                index.set_buffer(page, edited),
                "the index holds {}",
                page.display()
            );
            samples.push(ms(started));
        }
        set_buffer.push(json!({
            "page": page,
            "lines": text.lines().count(),
            "bytes": text.len(),
            "set_buffer": summary(samples),
        }));
    }
    drop(index);

    let (settings, _) = GardenSettings::read(&root);
    // Leave out pages whose titles clash, as `lsg preview` does.
    let excluded: Vec<String> = std::env::var("LSG_LEAVE_OUT")
        .map(|v| v.split(',').map(str::to_owned).collect())
        .unwrap_or_default();
    let excluded: Vec<&str> = excluded.iter().map(String::as_str).collect();
    let selection = NamespaceSelection::new(&[], &excluded)
        .expect("selection")
        .including_all();
    let options = SiteOptions {
        journals: true,
        page_urls: PageUrls::Readable,
        every_page: true,
        ..SiteOptions::default()
    };
    let started = Instant::now();
    let mut prepare_ms = 0.0;
    let mut renders = Vec::new();
    let mut text_renders = Vec::new();
    // Each page as `render_text` drew it with one letter typed, to compare with a fresh
    // preparation of the edited file.
    let mut fast_pages: Vec<(PathBuf, String, Option<Vec<u8>>)> = Vec::new();
    preview_site(
        &root,
        settings.filename_format,
        &selection,
        &options,
        &mut |site| {
            prepare_ms = ms(started);
            for page in &pages {
                let Some(route) = site.route(Path::new(page)).map(str::to_owned) else {
                    continue;
                };
                let text = std::fs::read_to_string(root.join(page)).expect("page text");
                let edited = typed(&text);
                let unchanged = site.render_text(page, &text).ok() == site.get(&route);
                let mut samples = Vec::new();
                let mut refused = None;
                for i in 0..40 {
                    let next = if i % 2 == 0 { &edited } else { &text };
                    let started = Instant::now();
                    let answer = site.render_text(page, next);
                    samples.push(ms(started));
                    if let Err(reason) = answer {
                        refused = Some(reason.to_string());
                    }
                }
                fast_pages.push((
                    page.clone(),
                    edited.clone(),
                    site.render_text(page, &edited).ok(),
                ));
                text_renders.push(json!({
                    "page": page,
                    "same_as_prepared_without_edit": unchanged,
                    "prepare_again": refused,
                    "render_text": summary(samples),
                }));
            }
            for page in &pages {
                let Some(route) = site.route(Path::new(page)).map(str::to_owned) else {
                    renders.push(json!({"page": page, "error": "no route"}));
                    continue;
                };
                let mut samples = Vec::new();
                let mut bytes = 0;
                for _ in 0..5 {
                    let started = Instant::now();
                    bytes = site.get(&route).map_or(0, |b| b.len());
                    samples.push(ms(started));
                }
                renders.push(json!({
                    "page": page,
                    "route": route,
                    "html_bytes": bytes,
                    "first_ms": samples[0],
                    "later": summary(samples[1..].to_vec()),
                }));
            }
        },
    )
    .expect("prepare the site");

    // Prepare the garden again with each edited page in its file, and compare.
    for ((page, edited, fast), report) in fast_pages.into_iter().zip(&mut text_renders) {
        let path = root.join(&page);
        let original = std::fs::read_to_string(&path).expect("page text");
        std::fs::write(&path, &edited).expect("write the edited page");
        let mut fresh = None;
        let prepared = preview_site(
            &root,
            settings.filename_format,
            &selection,
            &options,
            &mut |site| {
                let route = site.route(&page).map(str::to_owned);
                fresh = route.and_then(|route| site.get(&route));
            },
        );
        std::fs::write(&path, original).expect("put the page back");
        prepared.expect("prepare the edited garden");
        report["same_as_fresh_preparation"] = json!(fast.is_some() && fast == fresh);
    }

    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "garden_documents": documents,
            "index_load_ms": load_ms,
            "set_buffer": set_buffer,
            "site_prepare_ms": prepare_ms,
            "page_render": renders,
            "page_render_from_text": text_renders,
        }))
        .expect("json")
    );
}
