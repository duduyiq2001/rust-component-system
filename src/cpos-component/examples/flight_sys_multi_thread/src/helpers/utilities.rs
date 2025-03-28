use std::sync::atomic::{AtomicU64, Ordering};

pub static TIME: AtomicU64 = AtomicU64::new(0);

/// A helper function to increment the time.
pub fn increment_time() {
    TIME.fetch_add(1, Ordering::SeqCst);
    let cur_time = TIME.load(Ordering::SeqCst);
    eprintln!("current time: {cur_time}")
}

/// A helper function to get the current time.
pub fn current_time() -> u64 {
    TIME.load(Ordering::SeqCst)
}
