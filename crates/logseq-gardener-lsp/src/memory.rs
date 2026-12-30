//! Give the operating system back the memory a large answer used once the server is idle.
//!
//! A large answer, such as a rename across a namespace, briefly needs many times its own
//! size: `lsp-server` writes each answer from a `serde_json::Value`, which keeps every
//! object of the answer as its own map. The server frees all of it once the answer is
//! written, but on Linux glibc's allocator keeps the freed pages in the server's resident
//! memory until [`release_freed`] hands them back. On macOS the allocator already marks
//! them reusable, so the system's memory footprint drops, but `ps` counts them until the
//! system needs the memory; [`release_freed`] returns them right away.

use std::time::Duration;

/// How long the server waits after its last message before it gives memory back, so that
/// typing, which sends a message on each keystroke, never waits on it.
pub(crate) const IDLE: Duration = Duration::from_secs(2);

/// Return the pages the allocator holds but no allocation uses to the operating system.
pub(crate) fn release_freed() {
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            /// `malloc/malloc.h`: with no zone, every zone; with a goal of 0, as much as it can.
            fn malloc_zone_pressure_relief(zone: *mut std::ffi::c_void, goal: usize) -> usize;
        }
        // SAFETY: a null zone asks for every zone, and the call only returns free pages.
        unsafe {
            malloc_zone_pressure_relief(std::ptr::null_mut(), 0);
        }
    }
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: `malloc_trim` only returns free memory and takes no pointer.
    unsafe {
        libc::malloc_trim(0);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn giving_memory_back_keeps_what_is_still_in_use() {
        let kept: Vec<Vec<u8>> = (0..1000).map(|at| vec![at as u8; 1000]).collect();
        drop(
            (0..100_000)
                .map(|at| vec![at as u8; 100])
                .collect::<Vec<_>>(),
        );
        super::release_freed();
        for (at, block) in kept.iter().enumerate() {
            assert!(block.iter().all(|byte| *byte == at as u8));
        }
    }
}
