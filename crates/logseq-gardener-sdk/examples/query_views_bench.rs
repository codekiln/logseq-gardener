//! Times the lines drawn under each query of a page, after the page changes:
//! `cargo run --release --example query_views_bench -- <garden> <page path>`.
use logseq_gardener_sdk::index::{GardenIndex, QueryIndex};
use logseq_gardener_sdk::journals::JournalDate;
use std::path::Path;
use std::time::Instant;

fn main() {
    let mut args = std::env::args().skip(1);
    let root = args.next().expect("garden");
    let page = args.next().expect("page path");
    let index = GardenIndex::load(&root).unwrap();
    let mut queries = QueryIndex::default();
    let today = JournalDate::new(2026, 12, 29).unwrap();
    for round in 0..5 {
        queries.changed(Path::new(&page));
        let document = index.document(Path::new(&page)).unwrap();
        let started = Instant::now();
        let views = index.query_views(&mut queries, document, today, 0);
        println!(
            "round {round}: {} queries in {:?}",
            views.len(),
            started.elapsed()
        );
    }
}
