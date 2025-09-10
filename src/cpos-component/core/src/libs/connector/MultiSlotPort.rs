use crate::utilities::io::BasicComponentReadWrite::ComponentWriter;
use crossbeam_queue::ArrayQueue;
use std::sync::Arc;

struct MultiSlotPort<T> {
    queue: Arc<ArrayQueue<T>>,
}
struct MultiSlotPortWriter<T> {
    queue: Arc<ArrayQueue<T>>,
}

struct MultiSlotPortReader<T> {
    queue: Arc<ArrayQueue<T>>,
}
impl<T> MultiSlotPort<T> {
    /// Create a new dataport with initial data
    pub fn new(size: usize) -> Self {
        MultiSlotPort {
            queue: Arc::new(ArrayQueue::<T>::new(size)),
        }
    }

    /// Get a writer handle (exclusive write access)
    pub fn writer(&self) -> MultiSlotPortWriter<T> {
        MultiSlotPortWriter {
            queue: Arc::clone(&self.queue),
        }
    }

    /// Get a reader handle (shared read access)
    pub fn reader(&self) -> MultiSlotPortReader<T> {
        MultiSlotPortReader {
            queue: Arc::clone(&self.queue),
        }
    }
}

impl<T: std::fmt::Debug> ComponentWriter<T> for MultiSlotPortWriter<T> {
    /**
     * enforce that previous data has to be read,
     * before new data can be written to
     * effectively consumes the data
     */
    fn write_value(&self, new_data: T) {
        match self.queue.push(new_data) {
            Ok(()) => {
                eprintln!("data successfully pushed!");
            }
            Err(data) => {
                eprintln!("data {:?} can not be written to", data)
            }
        }
    }
}
impl<T: std::fmt::Debug> MultiSlotPortWriter<T> {
    fn force_push(&self, new_data: T) {
        self.queue.force_push(new_data);
        eprintln!("data successfully force pushed!");
    }
}

impl<T: std::fmt::Debug> MultiSlotPortReader<T> {
    /**
     * enforce that previous data has to be read,
     * before new data can be written to
     * effectively consumes the data
     */
    fn read_queue(&self) -> Option<T> {
        match self.queue.pop() {
            Some(data) => {
                eprintln!("data {:?} successfully popped", data);
                return Some(data);
            }
            None => {
                eprintln!("queue is empty");
                return None;
            }
        }
    }
}
