use super::BasicDeployer::BasicDeployer;
use crate::libs::component::ActiveComponent::{DualPeriodAsyncComponent, MultiActiveComponent};
use crate::utilities::scheduling::SchedulingStrategy::SchedulingStrategy;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::{hint, thread};

pub struct ScheduledPreciseMultithreadDeployer {
    sync_components: Vec<(Arc<Mutex<Box<dyn MultiActiveComponent>>>, Duration)>,
    async_components: Vec<Arc<dyn DualPeriodAsyncComponent>>,
    scheduler: Box<dyn SchedulingStrategy>,
    callback: Option<Box<dyn Fn()>>,
}

impl ScheduledPreciseMultithreadDeployer {
    pub fn new(scheduler: Box<dyn SchedulingStrategy>) -> Self {
        Self {
            sync_components: Vec::new(),
            async_components: Vec::new(),
            scheduler,
            callback: None,
        }
    }

    pub fn add_sync_component(&mut self, component: Box<dyn MultiActiveComponent>, period: Duration) {
        let wrapped = Arc::new(Mutex::new(component));
        self.sync_components.push((wrapped, period));
    }

    pub fn add_dual_period_component(&mut self, component: Arc<dyn DualPeriodAsyncComponent>) {
        self.async_components.push(component);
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

    fn set_thread_priority(priority: i32, policy: i32) -> Result<(), String> {
        unsafe {
            let param = libc::sched_param { sched_priority: priority };
            let result = libc::pthread_setschedparam(
                libc::pthread_self(),
                policy,
                &param
            );
            if result != 0 {
                return Err(format!("Failed to set thread priority: {}", result));
            }
        }
        Ok(())
    }

    /// Run schedulability analysis on all components
    fn analyze_schedulability(&self) -> bool {
        let mut all_periods = Vec::new();
        let mut all_execution_times = Vec::new();

        // Collect sync component periods and estimated execution times
        for (_, period) in &self.sync_components {
            all_periods.push(*period);
            // Estimate 10% of period as execution time (conservative)
            all_execution_times.push(Duration::from_nanos((period.as_nanos() / 10) as u64));
        }

        // Collect async component periods for both parts
        for component in &self.async_components {
            all_periods.push(component.period1());
            all_periods.push(component.period2());
            all_execution_times.push(component.execution_time1());
            all_execution_times.push(component.execution_time2());
        }

        self.scheduler.validate_task_set(&all_periods, &all_execution_times)
    }
}

impl BasicDeployer for ScheduledPreciseMultithreadDeployer {
    fn deploy(&mut self) {
        // Run schedulability analysis
        if !self.analyze_schedulability() {
            eprintln!("WARNING: Task set may not be schedulable under current configuration!");
        }

        let mut handles = vec![];

        // Deploy sync components
        for (component_arc, period) in self.sync_components.drain(..) {
            let priority = self.scheduler.assign_priority(period);
            let policy = self.scheduler.scheduling_policy();
            
            let handle = thread::spawn(move || {
                // Set thread priority
                if let Err(e) = Self::set_thread_priority(priority, policy) {
                    eprintln!("Warning: Could not set thread priority: {}", e);
                }
                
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

        // Deploy dual-period async components (Option A: Independent threads)
        for component in self.async_components.drain(..) {
            // Thread for part1
            let component_clone1 = Arc::clone(&component);
            let period1 = component.period1();
            let priority1 = self.scheduler.assign_priority(period1);
            let policy1 = self.scheduler.scheduling_policy();
            
            let handle1 = thread::spawn(move || {
                if let Err(e) = Self::set_thread_priority(priority1, policy1) {
                    eprintln!("Warning: Could not set part1 thread priority: {}", e);
                }
                
                let mut next_run = Instant::now();
                
                loop {
                    Self::hybrid_precision_sleep(next_run);
                    
                    // Clone Arc for subthread (safe since methods are &self)
                    let comp_clone = Arc::clone(&component_clone1);
                    let subthread_handle = thread::spawn(move || {
                        let _ = comp_clone.async_run_part1();
                    });
                    drop(subthread_handle);
                    
                    next_run += period1;
                }
            });
            handles.push(handle1);

            // Thread for part2
            let component_clone2 = Arc::clone(&component);
            let period2 = component.period2();
            let priority2 = self.scheduler.assign_priority(period2);
            let policy2 = self.scheduler.scheduling_policy();
            
            let handle2 = thread::spawn(move || {
                if let Err(e) = Self::set_thread_priority(priority2, policy2) {
                    eprintln!("Warning: Could not set part2 thread priority: {}", e);
                }
                
                let mut next_run = Instant::now();
                
                loop {
                    Self::hybrid_precision_sleep(next_run);
                    
                    // Clone Arc for subthread (safe since methods are &self)
                    let comp_clone = Arc::clone(&component_clone2);
                    let subthread_handle = thread::spawn(move || {
                        let _ = comp_clone.async_run_part2();
                    });
                    drop(subthread_handle);
                    
                    next_run += period2;
                }
            });
            handles.push(handle2);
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