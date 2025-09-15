use super::BasicComponent::BasicComponent;
use std::time::Duration;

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

    fn is_active(&self) -> bool {
        true
    }
}
