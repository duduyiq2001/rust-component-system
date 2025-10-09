use super::BasicComponent::BasicComponent;
use std::time::Duration;
use std::sync::Arc;

/// Period management errors
#[derive(Debug)]
pub enum PeriodChangeError {
    NotSchedulable,
    ComponentNotFound,
    InvalidPeriod,
}

/// Period manager trait for centralized period management
pub trait PeriodManager: Send + Sync {
    /// Central method to handle all period change requests
    fn handle_period_change(&mut self, component_name: String, new_period: Duration) -> Result<(), PeriodChangeError>;

    /// Get current period for a component
    fn get_component_period(&self, component_name: &str) -> Option<Duration>;

    /// Get current priority for a component
    fn get_component_priority(&self, component_name: &str) -> Option<i32>;
}

/// Basic active component (no period, can be single or multi-threaded)
pub trait ActiveComponent: BasicComponent + Send + Sync {
    fn run(&mut self) -> Result<(), u8>;
    fn is_active(&self) -> bool {
        true
    }
}

/// Basic async component (no period, spawns one thread)
pub trait AsyncActiveComponent: BasicComponent + Send + Sync {
    fn async_run(&self) -> Result<(), u8>;
    fn async_task(&self) -> Result<(), u8>;
    fn is_active(&self) -> bool {
        true
    }
}

/// Period-based active component (with period, multi-threaded safe)
pub trait PeriodBasedActiveComponent: BasicComponent + Send + Sync {
    fn run(&mut self) -> Result<(), u8>;

    /// Component specifies its own execution period
    fn period(&self) -> Duration;

    /// Execution time estimate for schedulability analysis
    fn execution_time(&self) -> Duration {
        // Conservative default: 10% of period
        Duration::from_nanos((self.period().as_nanos() / 10) as u64)
    }

    /// Get reference to the shared period manager (set by deployer)
    fn get_period_manager(&self) -> Option<Arc<dyn PeriodManager>>;

    /// Set the period manager reference (called by deployer during setup)
    fn set_period_manager(&mut self, period_manager: Arc<dyn PeriodManager>);

    /// Modify the component's period (called by period manager)
    fn modify_period(&mut self, new_period: Duration) {
        println!("Component {} period changed to {:?}", self.get_component_name(), new_period);
    }

    fn is_active(&self) -> bool {
        true
    }
}

/// Dual-period async component (TWO operations, TWO threads)
/// Each part runs independently with its own period and priority
pub trait DualPeriodAsyncComponent: BasicComponent + Send + Sync {
    /// First async operation (e.g., fast sensor reading)
    fn async_run_part1(&self) -> Result<(), u8>;

    /// Second async operation (e.g., slow computation/fusion)
    fn async_run_part2(&self) -> Result<(), u8>;

    /// Period for part1 operations
    fn period1(&self) -> Duration;

    /// Period for part2 operations
    fn period2(&self) -> Duration;

    /// Execution time estimate for part1 (for schedulability analysis)
    fn execution_time1(&self) -> Duration {
        Duration::from_nanos((self.period1().as_nanos() / 10) as u64)
    }

    /// Execution time estimate for part2 (for schedulability analysis)
    fn execution_time2(&self) -> Duration {
        Duration::from_nanos((self.period2().as_nanos() / 10) as u64)
    }

    /// Get reference to the shared period manager (set by deployer)
    fn get_period_manager(&self) -> Option<Arc<dyn PeriodManager>>;

    /// Set the period manager reference (called by deployer during setup)
    fn set_period_manager(&mut self, period_manager: Arc<dyn PeriodManager>);

    /// Get unique component name for part1 period management
    fn get_component_name1(&self) -> String {
        format!("{}_part1", self.get_component_name())
    }

    /// Get unique component name for part2 period management
    fn get_component_name2(&self) -> String {
        format!("{}_part2", self.get_component_name())
    }

    /// Modify the period for part1 (called by period manager)
    fn modify_period1(&mut self, new_period: Duration) {
        println!("Component {} part1 period changed to {:?}", self.get_component_name(), new_period);
    }

    /// Modify the period for part2 (called by period manager)
    fn modify_period2(&mut self, new_period: Duration) {
        println!("Component {} part2 period changed to {:?}", self.get_component_name(), new_period);
    }

    fn is_active(&self) -> bool {
        true
    }
}
