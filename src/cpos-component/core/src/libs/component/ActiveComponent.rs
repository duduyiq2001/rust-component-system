use super::BasicComponent::BasicComponent;
use crate::libs::connector::MultiSlotPort::MultiSlotPortWriter;
use crate::utilities::io::BasicComponentReadWrite::ComponentWriter;
use std::sync::Arc;
use std::time::Duration;

/// Period change request structure
#[derive(Debug, Clone)]
pub struct PeriodChangeRequest {
    pub component_name: String,
    pub new_period: Duration,
}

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
    fn handle_period_change(
        &mut self,
        component_name: String,
        new_period: Duration,
    ) -> Result<(), PeriodChangeError>;

    /// Get current period for a component
    fn get_component_period(&self, component_name: &str) -> Option<Duration>;

    /// Get current priority for a component
    fn get_component_priority(&self, component_name: &str) -> Option<i32>;

    /// Run loop for period manager (checks and handles period change requests)
    fn run(&mut self);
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

    /// Internal: Modify the component's period (called by period manager only)
    fn modify_period(&mut self, new_period: Duration) {
        println!(
            "Component {} period changed to {:?}",
            self.get_component_name(),
            new_period
        );
    }

    /// Get a reference to the request queue writer (if set)
    fn get_request_writer(&self) -> Option<&MultiSlotPortWriter<PeriodChangeRequest>>;

    /// Set the request queue writer (called by deployer during setup)
    fn set_request_writer(&mut self, writer: MultiSlotPortWriter<PeriodChangeRequest>);

    /// Request a period change (sends request to period manager via queue)
    /// The period manager's run() loop will process this request
    fn request_period_change(&self, new_period: Duration) {
        if let Some(writer) = self.get_request_writer() {
            let request = PeriodChangeRequest {
                component_name: self.get_component_name(),
                new_period,
            };
            writer.write_value(request);
        } else {
            eprintln!(
                "Component {} has no request writer set!",
                self.get_component_name()
            );
        }
    }

    fn is_active(&self) -> bool {
        true
    }
}

pub trait PeriodStrictActiveComponent: PeriodBasedActiveComponent {
    fn get_period_options(&self) -> Arc<Vec<Duration>>;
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

    /// Get unique component name for part1 period management
    fn get_component_name1(&self) -> String {
        format!("{}_part1", self.get_component_name())
    }

    /// Get unique component name for part2 period management
    fn get_component_name2(&self) -> String {
        format!("{}_part2", self.get_component_name())
    }

    /// Internal: Modify the period for part1 (called by period manager only)
    fn modify_period1(&mut self, new_period: Duration) {
        println!(
            "Component {} part1 period changed to {:?}",
            self.get_component_name(),
            new_period
        );
    }

    /// Internal: Modify the period for part2 (called by period manager only)
    fn modify_period2(&mut self, new_period: Duration) {
        println!(
            "Component {} part2 period changed to {:?}",
            self.get_component_name(),
            new_period
        );
    }

    /// Get a reference to the request queue writer (if set)
    fn get_request_writer(&self) -> Option<&MultiSlotPortWriter<PeriodChangeRequest>>;

    /// Set the request queue writer (called by deployer during setup)
    fn set_request_writer(&mut self, writer: MultiSlotPortWriter<PeriodChangeRequest>);

    /// Request a period change for part1 (sends request to period manager via queue)
    fn request_period_change1(&self, new_period: Duration) {
        if let Some(writer) = self.get_request_writer() {
            let request = PeriodChangeRequest {
                component_name: self.get_component_name1(),
                new_period,
            };
            writer.write_value(request);
        } else {
            eprintln!(
                "Component {} has no request writer set!",
                self.get_component_name()
            );
        }
    }

    /// Request a period change for part2 (sends request to period manager via queue)
    fn request_period_change2(&self, new_period: Duration) {
        if let Some(writer) = self.get_request_writer() {
            let request = PeriodChangeRequest {
                component_name: self.get_component_name2(),
                new_period,
            };
            writer.write_value(request);
        } else {
            eprintln!(
                "Component {} has no request writer set!",
                self.get_component_name()
            );
        }
    }

    fn is_active(&self) -> bool {
        true
    }
}

pub trait DualPeriodStrictActiveComponent: DualPeriodAsyncComponent {
    fn get_period_options1(&self) -> Arc<Vec<Duration>>;
    fn get_period_options2(&self) -> Arc<Vec<Duration>>;
}
