use std::time::Duration;

/// Trait for different scheduling strategies
pub trait SchedulingStrategy {
    /// Assign priority based on component period
    /// Returns Linux thread priority (lower number = higher priority)
    /// Range: 1-99 for real-time scheduling (SCHED_FIFO/SCHED_RR)
    fn assign_priority(&self, period: Duration) -> i32;
    
    /// Get scheduling policy (e.g., SCHED_FIFO, SCHED_RR)
    fn scheduling_policy(&self) -> i32 {
        libc::SCHED_FIFO // Default to FIFO
    }
    
    /// Validate if task set is schedulable (optional implementation)
    fn validate_task_set(&self, _periods: &[Duration], _execution_times: &[Duration]) -> bool {
        true // Default: assume schedulable
    }
}

/// Priority levels for different types of tasks
#[derive(Debug, Clone, Copy)]
pub enum PriorityLevel {
    Critical = 90,    // Highest priority for critical tasks
    High = 70,        // High priority tasks  
    Medium = 50,      // Medium priority tasks
    Low = 30,         // Low priority tasks
    Background = 10,  // Background tasks
}

impl PriorityLevel {
    pub fn as_i32(self) -> i32 {
        self as i32
    }
}