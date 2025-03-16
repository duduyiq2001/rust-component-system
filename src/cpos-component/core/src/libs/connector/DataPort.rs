/*
 Dataport facilitates inter component communication through
 Shared Memory

*/
// buffered dataport vs non buffered?
use crate::utilities::io::BasicComponentReadWrite::{ComponentReader, ComponentWriter};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock, RwLockReadGuard};

/// A simple single-writer, multi-reader shared dataport
pub struct DataPort<T> {
    inner: Arc<RwLock<T>>,
    data_ready: Arc<AtomicBool>,
}

impl<T> DataPort<T> {
    /// Create a new dataport with initial data
    pub fn new(initial: T) -> Self {
        DataPort {
            inner: Arc::new(RwLock::new(initial)),
            data_ready: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Get a writer handle (exclusive write access)
    pub fn writer(&self) -> DataPortWriter<T> {
        DataPortWriter {
            inner: Arc::clone(&self.inner),
            data_ready: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Get a reader handle (shared read access)
    pub fn reader(&self) -> DataPortReader<T> {
        DataPortReader {
            inner: Arc::clone(&self.inner),
            data_ready: Arc::new(AtomicBool::new(false)),
        }
    }
}

pub struct DataPortWriter<T> {
    inner: Arc<RwLock<T>>,
    data_ready: Arc<AtomicBool>,
}

impl<T> ComponentWriter<T> for DataPortWriter<T> {
    /**
     * enforce that previous data has to be read,
     * before new data can be written to
     */
    fn write_value(&self, new_data: T) {
        if !self.data_ready.load(Ordering::Acquire) {
            if let Ok(mut guard) = self.inner.write() {
                *guard = new_data;
                self.data_ready.store(true, Ordering::Release);
            } else {
                // Handle lock poisoning, etc.
                panic!("write lock error");
            }
        } else {
            eprint!("data can not be written to!");
        }
    }
}

impl<T> DataPortWriter<T> {
    /**
     * every write will overwrite a previous value
     */
    pub fn write_value_overwrite(&self, new_data: T) {
        if let Ok(mut guard) = self.inner.write() {
            *guard = new_data;
            self.data_ready.store(true, Ordering::Release);
        } else {
            // Handle lock poisoning, etc.
            panic!("write lock error");
        }
    }
}
pub struct DataPortReader<T> {
    inner: Arc<RwLock<T>>,
    data_ready: Arc<AtomicBool>,
}
impl<T> DataPortReader<T> {
    pub fn is_ready(&self) -> bool {
        self.data_ready.load(Ordering::Acquire)
    }
}
impl<T> ComponentReader<T> for DataPortReader<T> {
    fn read_value(&self) -> Option<RwLockReadGuard<'_, T>> {
        // check the flag
        if !self.is_ready() {
            return None;
        }
        // read when ready
        if let Ok(guard) = self.inner.read() {
            Some(guard)
        } else {
            // Handle lock poisoning, etc.
            panic!("read lock error");
        }
    }
    /**
    client handler needs to reset dataport after each read.
    */
    fn reset(&self) {
        self.data_ready.store(false, Ordering::Release);
    }
}

// abstract the implementation with reader writer supertrait
