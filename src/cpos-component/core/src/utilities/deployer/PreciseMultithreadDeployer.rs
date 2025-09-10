use super::BasicDeployer::BasicDeployer;
use crate::libs::component::ActiveComponent::MultiActiveComponent;
use std::time::{Duration, Instant};
use std::{hint, thread};

pub struct PreciseMultithreadDeployer {
    components: Vec<(Box<dyn MultiActiveComponent>, Duration)>,
    callback: Option<Box<dyn Fn()>>,
}

impl PreciseMultithreadDeployer {
    pub fn new() -> Self {
        Self {
            components: Vec::new(),
            callback: None,
        }
    }

    pub fn add_component_with_period(&mut self, component: Box<dyn MultiActiveComponent>, period: Duration) {
        self.components.push((component, period));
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

        for (mut component, period) in self.components.drain(..) {
            let handle = thread::spawn(move || {
                let mut next_run = Instant::now();
                
                loop {
                    // Wait until it's time for the next execution
                    Self::hybrid_precision_sleep(next_run);
                    
                    // Spawn detached subthread for component execution
                    let component_ptr = &component as *const _ as *mut dyn MultiActiveComponent;
                    let subthread_handle = thread::spawn(move || {
                        unsafe {
                            (*component_ptr).run();
                        }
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