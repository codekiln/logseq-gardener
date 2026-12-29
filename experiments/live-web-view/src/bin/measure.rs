//! Time the parts of `lsg` a live web view would run after each edit, on a real garden:
//!
//! - loading the garden's index, which `lsg lsp` does once at start;
//! - replacing one page's text in the index, which `lsg lsp` does on every `didChange`;
//! - preparing the whole site, which `lsg preview` does after every save today;
//! - rendering one page of a prepared site with `lsg`'s real renderer.
//!
//! Usage: `measure <garden> <page> [<page>…]`, each page relative to the garden root.
//! Prints one JSON object.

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
    preview_site(
        &root,
        settings.filename_format,
        &selection,
        &options,
        &mut |site| {
            prepare_ms = ms(started);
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

    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "garden_documents": documents,
            "index_load_ms": load_ms,
            "set_buffer": set_buffer,
            "site_prepare_ms": prepare_ms,
            "page_render": renders,
        }))
        .expect("json")
    );
}
