use super::BasicDeployer::BasicDeployer;
use crate::libs::component::ActiveComponent::PeriodBasedActiveComponent;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::{hint, thread};

pub struct PreciseMultithreadDeployer {
    components: Vec<Arc<Mutex<Box<dyn PeriodBasedActiveComponent>>>>,
    callback: Option<Box<dyn Fn()>>,
}

impl PreciseMultithreadDeployer {
    pub fn new() -> Self {
        Self {
            components: Vec::new(),
            callback: None,
        }
    }

    pub fn add_component(&mut self, component: Box<dyn PeriodBasedActiveComponent>) {
        let wrapped = Arc::new(Mutex::new(component));
        self.components.push(wrapped);
    }

    pub fn add_callback(&mut self, func: Box<dyn Fn()>) {
        self.callback = Some(func);
    }

    fn hybrid_precision_sleep(target_time: Instant) {
        let now = Instant::now();
        if target_time <= now {
            return; // Already past target time
        }
        
        let remaining = target_time.duration_since(now);
        
        // Use std::thread::sleep for bulk of the delay (leaving ~1ms buffer)
        if remaining > Duration::from_millis(1) {
            thread::sleep(remaining - Duration::from_millis(1));
        }
        
        // Spin loop for final precision
        while Instant::now() < target_time {
            hint::spin_loop();
        }
    }
}

impl BasicDeployer for PreciseMultithreadDeployer {
    fn deploy(&mut self) {
        let mut handles = vec![];

        for component_arc in self.components.drain(..) {
            let handle = thread::spawn(move || {
                // Get period from component
                let period = {
                    let comp = component_arc.lock().unwrap();
                    comp.period()
                };

                let mut next_run = Instant::now();

                loop {
                    // Wait until it's time for the next execution
                    Self::hybrid_precision_sleep(next_run);

                    // Clone the Arc for the subthread
                    let component_clone = Arc::clone(&component_arc);
                    let subthread_handle = thread::spawn(move || {
                        let mut comp = component_clone.lock().unwrap();
                        let _ = comp.run(); // Safe mutable access
                    });

                    // Detach the subthread so it cleans up automatically
                    drop(subthread_handle);

                    // Schedule next run (drift-free)
                    next_run += period;
                }
            });
            handles.push(handle);
        }

        // Execute callback if provided
        if let Some(callback) = &self.callback {
            loop {
                callback();
                thread::sleep(Duration::from_millis(100)); // Callback every 100ms
            }
        } else {
            // Wait for all component threads to complete
            for handle in handles {
                handle.join().unwrap();
            }
        }
    }
}