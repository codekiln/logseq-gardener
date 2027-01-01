//! Measures the heap a loaded garden index keeps, and which parts of it hold the most:
//! `cargo run --release --example index_memory_bench -- <garden>`.
//!
//! A counting allocator reports the live heap after loading. Then it clones each part of
//! every document in turn and reports the heap the clones take, which is close to what
//! that part holds in the index. What the documents' parts don't account for is the
//! index's own maps of names, links and properties.
use logseq_gardener_sdk::index::GardenIndex;
use std::alloc::{GlobalAlloc, Layout, System};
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

fn megabytes(bytes: usize) -> f64 {
    bytes as f64 / 1_000_000.0
}

/// The heap the values `part` clones from every document take.
fn part<T>(
    index: &GardenIndex,
    part: impl Fn(&logseq_gardener_sdk::index::IndexedDocument) -> T,
) -> usize {
    let before = LIVE.load(Ordering::Relaxed);
    let clones: Vec<T> = index.documents().map(part).collect();
    let after = LIVE.load(Ordering::Relaxed);
    let size = after - before - clones.capacity() * std::mem::size_of::<T>();
    drop(clones);
    size
}

fn main() {
    let root = std::env::args().nth(1).expect("garden");
    let before = LIVE.load(Ordering::Relaxed);
    let started = Instant::now();
    let index = GardenIndex::load(&root).unwrap();
    let total = LIVE.load(Ordering::Relaxed) - before;
    let text: usize = index
        .documents()
        .map(|document| document.source().len())
        .sum();
    println!(
        "loaded {} documents in {:?}: {:.1} MB live heap for {:.1} MB of text ({:.1}x)",
        index.len(),
        started.elapsed(),
        megabytes(total),
        megabytes(text),
        total as f64 / text as f64
    );
    let shell = index.len() * std::mem::size_of::<logseq_gardener_sdk::index::IndexedDocument>();
    let mut rows: Vec<(&str, usize)> = vec![
        ("document structs themselves", shell),
        ("source text", part(&index, |d| d.document.source.clone())),
        (
            "parse (blocks without inline content)",
            part(&index, |d| d.document.parsed.clone()),
        ),
        (
            "title spellings",
            part(&index, |d| d.document.title_spellings.clone()),
        ),
        ("path", part(&index, |d| d.document.relative_path.clone())),
        ("line starts", part(&index, |d| d.lines.clone())),
        ("title", part(&index, |d| d.title.clone())),
        ("aliases", part(&index, |d| d.aliases.clone())),
        ("occurrences", part(&index, |d| d.occurrences.clone())),
        ("page spellings", part(&index, |d| d.page_spellings.clone())),
        ("kept spellings", part(&index, |d| d.kept_spellings.clone())),
        ("property names", part(&index, |d| d.property_names.clone())),
        ("properties", part(&index, |d| d.properties.clone())),
        ("block ids", part(&index, |d| d.block_ids.clone())),
        ("asset links", part(&index, |d| d.asset_links.clone())),
        ("file links", part(&index, |d| d.file_links.clone())),
        ("image links", part(&index, |d| d.image_links.clone())),
        ("highlights", part(&index, |d| d.highlights.clone())),
        ("macros", part(&index, |d| d.macros.clone())),
        (
            "block delimiters",
            part(&index, |d| d.block_delimiters.clone()),
        ),
        ("drawers", part(&index, |d| d.drawers.clone())),
        ("bullets", part(&index, |d| d.bullets.clone())),
        ("planning dates", part(&index, |d| d.planning_dates.clone())),
    ];
    let whole = part(&index, |d| d.clone());
    let counted: usize = rows.iter().map(|(_, size)| size).sum();
    rows.push((
        "other document parts",
        whole.saturating_sub(counted - shell),
    ));
    rows.push(("index maps and caches", total.saturating_sub(whole + shell)));
    rows.sort_by_key(|row| std::cmp::Reverse(row.1));
    for (name, size) in rows {
        println!(
            "{:>8.1} MB {:>5.1}%  {name}",
            megabytes(size),
            100.0 * size as f64 / total as f64
        );
    }
}
