use super::BasicDeployer::BasicDeployer;
use crate::libs::component::ActiveComponent::{MultiActiveComponent, MultiAsyncActiveComponent};
use std::sync::Arc;
use std::{thread, time};
const TWO_SECOND: time::Duration = time::Duration::from_millis(2000);
pub struct MultiThreadDeployer {
    // Synchronous components
    components_sync: Vec<Box<dyn MultiActiveComponent>>,
    // Asynchronous components (using aRc because we're on a single thread)
    components_async: Vec<Arc<dyn MultiAsyncActiveComponent>>,
    // call back function to be called every iteration
    callback: Option<Box<dyn Fn()>>,
}
impl MultiThreadDeployer {
    pub fn new() -> Self {
        Self {
            components_sync: Vec::new(),
            components_async: Vec::new(),
            callback: None,
        }
    }

    // Add a synchronous component.
    pub fn add_sync_component(&mut self, cp: Box<dyn MultiActiveComponent>) {
        self.components_sync.push(cp);
    }

    // Add an asynchronous component.
    pub fn add_async_component(&mut self, cp: Arc<dyn MultiAsyncActiveComponent>) {
        self.components_async.push(cp);
    }
    // add call back
    pub fn add_callback(&mut self, func: Box<dyn Fn()>) {
        self.callback = Some(func);
    }
}
impl BasicDeployer for MultiThreadDeployer {
    fn deploy(self: &mut Self) {
        let mut handles = vec![];

        // Spawn threads for synchronous components
        for mut component in self.components_sync.drain(..) {
            let handle = thread::spawn(move || loop {
                component.run();
                // sleep two seconds
                thread::sleep(TWO_SECOND);
            });
            handles.push(handle);
        }

        // Spawn threads for asynchronous components (run + task)
        for component in self.components_async.iter() {
            // Spawn async_run thread
            let comp_run = Arc::clone(component);
            let handle_run = thread::spawn(move || loop {
                let _ = comp_run.async_run();
                // sleep two seconds
                thread::sleep(TWO_SECOND);
            });
            handles.push(handle_run);

            // Spawn async_task thread
            let comp_task = Arc::clone(component);
            let handle_task = thread::spawn(move || loop {
                let _ = comp_task.async_task();
            });
            handles.push(handle_task);
        }
        // looping call the call back
        if let Some(func) = &self.callback {
            loop {
                func();
                // sleep two seconds
                thread::sleep(TWO_SECOND);
            }
        }
        // Join all handles (cleanup)
        for handle in handles {
            let _ = handle.join();
        }
    }
}
