//! Times Logseq's page search over a list of names, one per line, for each prefix of a typed
//! text: `cargo run --release --example page_search_bench -- names.txt "mise file task"`.
use logseq_gardener_sdk::page_search::{LIMIT, PageSearch};
use std::time::Instant;

fn main() {
    let mut args = std::env::args().skip(1);
    let text = std::fs::read_to_string(args.next().expect("names file")).unwrap();
    let typed = args.next().unwrap_or_else(|| "mise file task".to_owned());
    let names: Vec<&str> = text.lines().collect();
    let started = Instant::now();
    let search = PageSearch::new(names.iter().copied());
    println!("index {} names: {:?}", names.len(), started.elapsed());
    let mut worst = std::time::Duration::ZERO;
    for end in typed.char_indices().map(|(at, c)| at + c.len_utf8()) {
        let query = &typed[..end];
        let started = Instant::now();
        let mut found = 0;
        for _ in 0..20 {
            found = search.search(query, LIMIT, |_| false).len();
        }
        let each = started.elapsed() / 20;
        worst = worst.max(each);
        println!("{query:?}: {each:?}, {found} found");
    }
    println!("slowest: {worst:?}");
}
