use super::BasicDeployer::BasicDeployer;
use crate::libs::component::ActiveComponent::{ActiveComponent, AsyncActiveComponent};
use std::sync::Arc;
use std::{thread, time};

const TWO_SECOND: time::Duration = time::Duration::from_millis(2000);

pub struct AsyncSingleThreadDeployer {
    // Synchronous components
    components_sync: Vec<Box<dyn ActiveComponent>>,
    // Asynchronous components (using aRc because we're on a single thread)
    components_async: Vec<Arc<dyn AsyncActiveComponent>>,
    // call back function to be called every iteration
    callback: Option<Box<dyn Fn()>>,
}
impl AsyncSingleThreadDeployer {
    pub fn new() -> Self {
        Self {
            components_sync: Vec::new(),
            components_async: Vec::new(),
            callback: None,
        }
    }

    // Add a synchronous component.
    pub fn add_sync_component(&mut self, cp: Box<dyn ActiveComponent>) {
        self.components_sync.push(cp);
    }

    // Add an asynchronous component.
    pub fn add_async_component(&mut self, cp: Arc<dyn AsyncActiveComponent>) {
        self.components_async.push(cp);
    }
    // add call back
    pub fn add_callback(&mut self, func: Box<dyn Fn()>) {
        self.callback = Some(func);
    }
}
impl BasicDeployer for AsyncSingleThreadDeployer {
    fn deploy(self: &mut Self) {
        // call run sequentially
        let mut idx: usize = 0;
        let sync_length = self.components_sync.len();
        let length: usize = self.components_sync.len() + self.components_async.len();
        for comp in &self.components_async {
            let comp_clone = Arc::clone(comp);
            // async tasks are only launched at the beginning using threads
            thread::spawn(move || {
                loop {
                    // Call the async_run method.
                    let _ = comp_clone.async_run();
                    // Sleep for two seconds
                    thread::sleep(TWO_SECOND);
                }
            });
        }
        loop {
            // call the call back every full iteration
            if idx % length == 0 {
                if let Some(func) = &self.callback {
                    func();
                }
            }
            if idx < sync_length {
                // calling sync components
                self.components_sync[idx].run();
            } else {
                // calling async components
                let component: Arc<dyn AsyncActiveComponent> =
                    Arc::clone(&self.components_async[idx - sync_length]);
                let _ = component.async_run();
            }
            idx = (idx + 1) % length;
            // sleep for two seconds
            thread::sleep(TWO_SECOND);
        }
    }
}
