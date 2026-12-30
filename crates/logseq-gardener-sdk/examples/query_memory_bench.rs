//! Measures the heap the query references keep, and how long queries take:
//! `cargo run --release --example query_memory_bench -- <garden> <page path>...`.
//!
//! A counting allocator reports the live heap after loading, after the first page's
//! queries build the query references, and after each later page's queries.
use logseq_gardener_sdk::index::{GardenIndex, QueryIndex};
use logseq_gardener_sdk::journals::JournalDate;
use std::alloc::{GlobalAlloc, Layout, System};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        LIVE.fetch_add(layout.size(), Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        LIVE.fetch_add(new_size, Ordering::Relaxed);
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn megabytes() -> f64 {
    LIVE.load(Ordering::Relaxed) as f64 / 1_000_000.0
}

fn main() {
    let mut args = std::env::args().skip(1);
    let root = args.next().expect("garden");
    let pages: Vec<String> = args.collect();
    let started = Instant::now();
    let index = GardenIndex::load(&root).unwrap();
    println!("loaded in {:?}: {:.1} MB", started.elapsed(), megabytes());
    let mut queries = QueryIndex::default();
    let today = JournalDate::new(2026, 12, 29).unwrap();
    for page in &pages {
        for round in 0..3 {
            let document = index.document(Path::new(page)).unwrap();
            let started = Instant::now();
            let views = index.query_views(&mut queries, document, today, 0);
            let matches: usize = views.iter().map(|view| format!("{view:?}").len()).sum();
            println!(
                "{page} round {round}: {} queries ({matches} bytes of results) in {:?}: {:.1} MB",
                views.len(),
                started.elapsed(),
                megabytes()
            );
        }
    }
    let started = Instant::now();
    let graph = index.page_graph(&mut queries, Path::new(&pages[0]), false);
    println!(
        "page graph: {} pages in {:?}: {:.1} MB",
        graph.map_or(0, |graph| graph.pages.len()),
        started.elapsed(),
        megabytes()
    );
}
