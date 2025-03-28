use super::BasicComponent::BasicComponent;
use async_trait::async_trait;
use std::sync::{Arc, RwLock};
pub trait ActiveComponent: BasicComponent {
    // run method should return results
    fn run(&mut self) -> Result<(), u8>;
    fn is_active(&self) -> bool {
        return true;
    }
}

/**
 * components that support running asynchronous tasks
 * but not protecting shared state with mutexes.
 */
#[async_trait]
pub trait AsyncActiveComponent: BasicComponent + Send + Sync {
    /**
     * a asychronous task
     */
    fn async_run(&self) -> Result<(), u8>;
    async fn async_task(&self) -> Result<(), u8>;
    fn is_active(&self) -> bool {
        return true;
    }
}

pub trait MultiAsyncActiveComponent: BasicComponent + Send + Sync {
    /**
     * a asychronous task
     */
    fn async_run(&self) -> Result<(), u8>;
    fn async_task(&self) -> Result<(), u8>;
    fn is_active(&self) -> bool {
        return true;
    }
}
pub trait MultiActiveComponent: BasicComponent + Send + Sync {
    // run method should return results
    fn run(&mut self) -> Result<(), u8>;
    fn is_active(&self) -> bool {
        return true;
    }
}
