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

/// Dual-period async component for Option A (Independent threads)
/// Each part runs independently with its own period and priority
pub trait DualPeriodAsyncComponent: BasicComponent + Send + Sync {
    /// First async operation (e.g., fast sensor reading)
    fn async_run_part1(&self) -> Result<(), u8>;
    
    /// Second async operation (e.g., slow computation/fusion)
    fn async_run_part2(&self) -> Result<(), u8>;
    
    /// Period for part1 operations
    fn period1(&self) -> std::time::Duration;
    
    /// Period for part2 operations
    fn period2(&self) -> std::time::Duration;
    
    /// Execution time estimate for part1 (for schedulability analysis)
    fn execution_time1(&self) -> std::time::Duration {
        std::time::Duration::from_micros(100) // Default estimate
    }
    
    /// Execution time estimate for part2 (for schedulability analysis)
    fn execution_time2(&self) -> std::time::Duration {
        std::time::Duration::from_millis(1) // Default estimate
    }
    
    fn is_active(&self) -> bool {
        true
    }
}
pub trait MultiActiveComponent: BasicComponent + Send + Sync {
    // run method should return results
    fn run(&mut self) -> Result<(), u8>;
    fn is_active(&self) -> bool {
        return true;
    }
}
