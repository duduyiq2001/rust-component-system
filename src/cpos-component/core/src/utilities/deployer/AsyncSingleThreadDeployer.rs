use super::BasicDeployer::BasicDeployer;
use crate::libs::component::ActiveComponent::{ActiveComponent, AsyncActiveComponent};
use std::sync::Arc;
use std::{thread, time};
use tokio::spawn;

const TWO_SECOND: time::Duration = time::Duration::from_millis(2000);

pub struct AsyncSingleThreadDeployer {
    // Synchronous components
    components_sync: Vec<Box<dyn ActiveComponent>>,
    // Asynchronous components (using aRc because we're on a single thread)
    components_async: Vec<Arc<dyn AsyncActiveComponent>>,
}
impl AsyncSingleThreadDeployer {
    pub fn new() -> Self {
        Self {
            components_sync: Vec::new(),
            components_async: Vec::new(),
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
}
impl BasicDeployer for AsyncSingleThreadDeployer {
    fn deploy(self: &mut Self) {
        // call run sequentially
        let mut idx: usize = 0;
        let sync_length = self.components_sync.len();
        let length: usize = self.components_sync.len() + self.components_async.len();
        for comp in &self.components_async {
            let comp_clone = Arc::clone(comp);
            // async tasks are only launched at the beginning
            spawn(async move {
                loop {
                    // Call the async process_input method.
                    comp_clone.async_task().await;
                    // Optionally yield or break out of the loop.
                }
            });
        }
        loop {
            if idx < sync_length {
                self.components_sync[idx].run();
            } else {
                // Reconstruct the Arc for the trait method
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
