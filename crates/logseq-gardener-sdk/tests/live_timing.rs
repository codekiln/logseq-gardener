//! Times `render_text` on one page of a real garden, as the live view calls it.
//! `LSG_TIMING_GARDEN=<garden> LSG_TIMING_PAGE=<page> cargo test --release --test live_timing -- --ignored --nocapture`

use std::path::Path;

use logseq_gardener_sdk::garden_settings::GardenSettings;
use logseq_gardener_sdk::publishing::NamespaceSelection;
use logseq_gardener_sdk::site::serving::local_options;
use logseq_gardener_sdk::site::{SiteOptions, preview_site};

#[test]
#[ignore = "times a page of the garden in LSG_TIMING_GARDEN"]
fn time_render_text() {
    let root = std::env::var("LSG_TIMING_GARDEN").unwrap();
    let page = std::env::var("LSG_TIMING_PAGE").unwrap();
    let root = Path::new(&root);
    let (settings, _) = GardenSettings::read(root);
    let selection = NamespaceSelection::new(&[], &["README"])
        .unwrap()
        .including_all();
    for anchors in [false, true] {
        let options = SiteOptions {
            source_anchors: anchors,
            ..local_options()
        };
        preview_site(
            root,
            settings.filename_format,
            &selection,
            &options,
            &mut |site| {
                let text = std::fs::read_to_string(root.join(&page)).unwrap();
                let mut times = Vec::new();
                for i in 0..20 {
                    let edited = format!("{text}{}", if i % 2 == 0 { "x" } else { "" });
                    let started = std::time::Instant::now();
                    let _ = site.render_text(Path::new(&page), &edited).unwrap();
                    times.push(started.elapsed().as_secs_f64() * 1000.0);
                }
                times.sort_by(f64::total_cmp);
                eprintln!("anchors {anchors}: median {:.1} ms", times[times.len() / 2]);
            },
        )
        .unwrap();
    }
}
