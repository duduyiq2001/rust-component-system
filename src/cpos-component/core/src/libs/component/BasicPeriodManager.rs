use super::ActiveComponent::{PeriodManager, PeriodChangeError, PeriodBasedActiveComponent, DualPeriodAsyncComponent};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

/// Basic implementation of PeriodManager with schedulability testing
pub struct BasicPeriodManager {
    single_period_components: RwLock<HashMap<String, Arc<Mutex<dyn PeriodBasedActiveComponent>>>>,
    dual_period_components: RwLock<HashMap<String, Arc<Mutex<dyn DualPeriodAsyncComponent>>>>,
}

impl BasicPeriodManager {
    pub fn new() -> Self {
        Self {
            single_period_components: RwLock::new(HashMap::new()),
            dual_period_components: RwLock::new(HashMap::new()),
        }
    }

    /// Register a single-period component with the manager
    pub fn register_single_period_component(&self, component_ref: Arc<Mutex<dyn PeriodBasedActiveComponent>>) {
        let mut single_components = self.single_period_components.write().unwrap();
        let component_name = component_ref.lock().unwrap().get_component_name();
        single_components.insert(component_name, component_ref);
    }

    /// Register a dual-period component with the manager
    pub fn register_dual_period_component(&self, component_ref: Arc<Mutex<dyn DualPeriodAsyncComponent>>) {
        let mut dual_components = self.dual_period_components.write().unwrap();
        let component_name1 = component_ref.lock().unwrap().get_component_name1();
        let component_name2 = component_ref.lock().unwrap().get_component_name2();
        dual_components.insert(component_name1, component_ref.clone());
        dual_components.insert(component_name2, component_ref);
    }

    /// Get all component periods for schedulability analysis
    fn get_all_component_periods(&self) -> Vec<(String, Duration, Duration)> {
        let mut all_periods = Vec::new();

        // Get single period components
        let single_components = self.single_period_components.read().unwrap();
        for (component_id, component_ref) in single_components.iter() {
            if let Ok(component) = component_ref.lock() {
                all_periods.push((
                    component_id.clone(),
                    component.period(),
                    component.execution_time()
                ));
            }
        }

        // Get dual period components - need to avoid duplicates since both parts map to same component
        let dual_components = self.dual_period_components.read().unwrap();
        let mut processed_dual_components = std::collections::HashSet::new();
        for (component_id, component_ref) in dual_components.iter() {
            if let Ok(component) = component_ref.lock() {
                // Use the base component name to avoid processing same component twice
                let base_name = component.get_component_name();
                if processed_dual_components.insert(base_name) {
                    all_periods.push((
                        component.get_component_name1(),
                        component.period1(),
                        component.execution_time1()
                    ));
                    all_periods.push((
                        component.get_component_name2(),
                        component.period2(),
                        component.execution_time2()
                    ));
                }
            }
        }

        all_periods
    }

    /// Test schedulability with new harmonic periods
    fn test_schedulability_with_harmonic_periods(&self, new_periods: &[(String, Duration)]) -> bool {
        let single_components = self.single_period_components.read().unwrap();
        let dual_components = self.dual_period_components.read().unwrap();

        if single_components.is_empty() && dual_components.is_empty() {
            return true;
        }

        // Create lookup for new periods
        let new_period_map: std::collections::HashMap<&String, &Duration> = new_periods.iter()
            .map(|(k, v)| (k, v))
            .collect();

        let mut utilization = 0.0;
        let mut total_components = 0;

        // Calculate utilization for single period components
        for (component_id, component_ref) in single_components.iter() {
            if let Ok(component) = component_ref.lock() {
                let fallback = component.period();
                let period = if let Some(p) = new_period_map.get(component_id) {
                    p
                } else {
                    &fallback
                };
                let period_secs = period.as_secs_f64();
                let exec_secs = component.execution_time().as_secs_f64();
                if period_secs > 0.0 {
                    utilization += exec_secs / period_secs;
                } else {
                    utilization += 1.0; // Invalid period, assume worst case
                }
                total_components += 1;
            }
        }

        // Calculate utilization for dual period components
        let mut processed_dual_components = std::collections::HashSet::new();
        for (component_id, component_ref) in dual_components.iter() {
            if let Ok(component) = component_ref.lock() {
                let base_name = component.get_component_name();
                if processed_dual_components.insert(base_name) {
                    // Part 1
                    let id1 = component.get_component_name1();
                    let fallback1 = component.period1();
                    let period1 = if let Some(p) = new_period_map.get(&id1) {
                        p
                    } else {
                        &fallback1
                    };
                    let period1_secs = period1.as_secs_f64();
                    let exec1_secs = component.execution_time1().as_secs_f64();
                    if period1_secs > 0.0 {
                        utilization += exec1_secs / period1_secs;
                    } else {
                        utilization += 1.0;
                    }

                    // Part 2
                    let id2 = component.get_component_name2();
                    let fallback2 = component.period2();
                    let period2 = if let Some(p) = new_period_map.get(&id2) {
                        p
                    } else {
                        &fallback2
                    };
                    let period2_secs = period2.as_secs_f64();
                    let exec2_secs = component.execution_time2().as_secs_f64();
                    if period2_secs > 0.0 {
                        utilization += exec2_secs / period2_secs;
                    } else {
                        utilization += 1.0;
                    }

                    total_components += 2;
                }
            }
        }

        // RMS schedulability bound: U ≤ n(2^(1/n) - 1)
        let n = total_components as f64;
        let bound = n * (2.0_f64.powf(1.0 / n) - 1.0);

        utilization <= bound
    }

    /// Calculate new harmonic periods for all components when one component changes
    fn calculate_new_harmonic_system(&self, requesting_component: &String, requested_period: Duration) -> Vec<(String, Duration)> {
        let current_periods = self.get_all_component_periods();
        let mut new_periods = Vec::new();

        // Find the current period of the requesting component
        let requesting_current_period = current_periods.iter()
            .find(|(id, _, _)| *id == *requesting_component)
            .map(|(_, period, _)| *period);

        if let Some(old_period) = requesting_current_period {
            // Calculate the scaling factor
            let scale_factor = requested_period.as_nanos() as f64 / old_period.as_nanos() as f64;

            // Apply proportional scaling to all components
            for (component_id, current_period, _) in current_periods {
                let new_period = if component_id == *requesting_component {
                    requested_period // Requesting component gets exactly what it asked for
                } else {
                    // Scale other components proportionally
                    let scaled_nanos = (current_period.as_nanos() as f64 * scale_factor) as u64;
                    Duration::from_nanos(scaled_nanos)
                };
                new_periods.push((component_id, new_period));
            }
        }

        new_periods
    }

    /// Notify all components about their new periods by calling modify_period
    fn notify_components(&self, changes: &[(String, Duration)]) {
        let single_components = self.single_period_components.read().unwrap();
        let dual_components = self.dual_period_components.read().unwrap();

        for (component_id, new_period) in changes {
            // O(1) lookup in single period components
            if let Some(component_ref) = single_components.get(component_id) {
                if let Ok(mut component) = component_ref.lock() {
                    component.modify_period(*new_period);
                }
                continue;
            }

            // O(1) lookup in dual period components
            if let Some(component_ref) = dual_components.get(component_id) {
                if let Ok(mut component) = component_ref.lock() {
                    if component.get_component_name1() == *component_id {
                        component.modify_period1(*new_period);
                    } else if component.get_component_name2() == *component_id {
                        component.modify_period2(*new_period);
                    }
                }
                continue;
            }

            println!("Component {:?} not found for period change", component_id);
        }
    }
}

impl PeriodManager for BasicPeriodManager {
    fn handle_period_change(&mut self, component_id: String, new_period: Duration) -> Result<(), PeriodChangeError> {
        if new_period.is_zero() {
            return Err(PeriodChangeError::InvalidPeriod);
        }

        // O(1) check if component exists
        let single_components = self.single_period_components.read().unwrap();
        let dual_components = self.dual_period_components.read().unwrap();

        let exists = single_components.contains_key(&component_id) || dual_components.contains_key(&component_id);
        drop(single_components);
        drop(dual_components);

        if !exists {
            return Err(PeriodChangeError::ComponentNotFound);
        }

        // Calculate new harmonic periods for all components
        let new_harmonic_periods = self.calculate_new_harmonic_system(&component_id, new_period);

        // Test schedulability FIRST with new harmonic periods
        if !self.test_schedulability_with_harmonic_periods(&new_harmonic_periods) {
            return Err(PeriodChangeError::NotSchedulable);
        }

        // Notify all components to actually change their periods
        self.notify_components(&new_harmonic_periods);
        Ok(())
    }

    fn get_component_period(&self, component_name: &str) -> Option<Duration> {
        // O(1) lookup in single period components
        let single_components = self.single_period_components.read().unwrap();
        if let Some(component_ref) = single_components.get(component_name) {
            if let Ok(component) = component_ref.lock() {
                return Some(component.period());
            }
        }

        // O(1) lookup in dual period components
        let dual_components = self.dual_period_components.read().unwrap();
        if let Some(component_ref) = dual_components.get(component_name) {
            if let Ok(component) = component_ref.lock() {
                if component.get_component_name1() == component_name {
                    return Some(component.period1());
                } else if component.get_component_name2() == component_name {
                    return Some(component.period2());
                }
            }
        }

        None
    }

    fn get_component_priority(&self, component_name: &str) -> Option<i32> {
        if let Some(period) = self.get_component_period(component_name) {
            // Calculate RMS priority (shorter period = higher priority)
            let period_us = period.as_micros() as u64;
            if period_us == 0 {
                return Some(i32::MAX);
            }
            // Simple priority assignment: invert period (shorter = higher number)
            let max_period_us = 1_000_000u64; // 1 second reference
            Some(((max_period_us / period_us.max(1)).min(99) as i32).max(1))
        } else {
            None
        }
    }
}
