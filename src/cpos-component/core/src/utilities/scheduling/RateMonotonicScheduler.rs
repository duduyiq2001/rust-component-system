use super::SchedulingStrategy::{SchedulingStrategy, PriorityLevel};
use std::time::Duration;

/// Rate Monotonic Scheduling implementation
/// Assigns higher priority to tasks with shorter periods
pub struct RateMonotonicScheduler {
    /// Minimum period threshold (tasks shorter than this get critical priority)
    min_period_threshold: Duration,
    /// Maximum period threshold (tasks longer than this get background priority)
    max_period_threshold: Duration,
}

impl RateMonotonicScheduler {
    pub fn new() -> Self {
        Self {
            min_period_threshold: Duration::from_millis(1),    // 1ms
            max_period_threshold: Duration::from_secs(1),      // 1 second
        }
    }
    
    pub fn with_thresholds(min_threshold: Duration, max_threshold: Duration) -> Self {
        Self {
            min_period_threshold: min_threshold,
            max_period_threshold: max_threshold,
        }
    }
}

impl SchedulingStrategy for RateMonotonicScheduler {
    fn assign_priority(&self, period: Duration) -> i32 {
        let period_ms = period.as_millis() as u64;
        
        // Rate Monotonic: shorter period = higher priority
        match period {
            p if p <= self.min_period_threshold => PriorityLevel::Critical.as_i32(),
            p if p <= Duration::from_millis(10) => PriorityLevel::High.as_i32(),
            p if p <= Duration::from_millis(50) => PriorityLevel::Medium.as_i32(),
            p if p <= Duration::from_millis(200) => PriorityLevel::Low.as_i32(),
            _ => PriorityLevel::Background.as_i32(),
        }
    }
    
    fn scheduling_policy(&self) -> i32 {
        libc::SCHED_FIFO // Use FIFO for deterministic scheduling
    }
    
    /// RMS Schedulability Test: U = Σ(Ci/Ti) ≤ n(2^(1/n) - 1)
    fn validate_task_set(&self, periods: &[Duration], execution_times: &[Duration]) -> bool {
        if periods.len() != execution_times.len() || periods.is_empty() {
            return false;
        }
        
        let n = periods.len() as f64;
        
        // Calculate total utilization
        let total_utilization: f64 = periods
            .iter()
            .zip(execution_times.iter())
            .map(|(period, exec_time)| {
                exec_time.as_nanos() as f64 / period.as_nanos() as f64
            })
            .sum();
        
        // RMS bound: n(2^(1/n) - 1)
        let rms_bound = n * ((2.0_f64).powf(1.0 / n) - 1.0);
        
        eprintln!("RMS Schedulability Analysis:");
        eprintln!("  Total utilization: {:.3}", total_utilization);
        eprintln!("  RMS bound: {:.3}", rms_bound);
        eprintln!("  Schedulable: {}", total_utilization <= rms_bound);
        
        total_utilization <= rms_bound
    }
}

impl Default for RateMonotonicScheduler {
    fn default() -> Self {
        Self::new()
    }
}