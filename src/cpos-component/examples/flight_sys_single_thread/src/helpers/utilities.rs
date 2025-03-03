use std::sync::atomic::{AtomicU64, Ordering};

pub static TIME: AtomicU128 = AtomicU128::new(0);

/// A helper function to increment the time.
pub fn increment_time() {
    TIME.fetch_add(1, Ordering::SeqCst);
}

/// A helper function to get the current time.
pub fn current_time() -> u128 {
    TIME.load(Ordering::SeqCst)
}