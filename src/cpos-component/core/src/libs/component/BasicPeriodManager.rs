use super::ActiveComponent::{
    DualPeriodAsyncComponent, DualPeriodStrictActiveComponent, PeriodBasedActiveComponent,
    PeriodChangeError, PeriodChangeRequest, PeriodManager, PeriodStrictActiveComponent,
};
use super::PeriodManagementStrategy::{
    HarmonicPeriodStrategy, ProportionalHarmonicStrategy, RMSSchedulabilityStrategy,
    SchedulabilityStrategy, StrictHarmonicStrategy, StrictSchedulabilityStrategy,
};
use crate::libs::connector::MultiSlotPort::{
    MultiSlotPort, MultiSlotPortReader, MultiSlotPortWriter,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

/// Macro to generate common period manager implementation methods
macro_rules! impl_period_manager_common {
    ($manager_type:ty, $single_trait:ty, $dual_trait:ty) => {
        impl $manager_type {
            // Note: new() must be implemented manually for each manager type
            // due to different strategy types and fields

            pub fn get_request_writer(&self) -> Arc<MultiSlotPortWriter<PeriodChangeRequest>> {
                Arc::clone(&self.request_queue_writer)
            }

            pub fn register_single_period_component(
                &self,
                component_ref: Arc<Mutex<$single_trait>>,
            ) {
                let mut single_components = self.single_period_components.write().unwrap();
                let component_name = component_ref.lock().unwrap().get_component_name();
                single_components.insert(component_name, component_ref);
            }

            pub fn register_dual_period_component(&self, component_ref: Arc<Mutex<$dual_trait>>) {
                let mut dual_components = self.dual_period_components.write().unwrap();
                let component_name1 = component_ref.lock().unwrap().get_component_name1();
                let component_name2 = component_ref.lock().unwrap().get_component_name2();
                dual_components.insert(component_name1, component_ref.clone());
                dual_components.insert(component_name2, component_ref);
            }

            fn get_all_component_periods(&self) -> HashMap<String, (Duration, Duration)> {
                let mut all_periods = HashMap::new();

                let single_components = self.single_period_components.read().unwrap();
                for (component_id, component_ref) in single_components.iter() {
                    if let Ok(component) = component_ref.lock() {
                        all_periods.insert(
                            component_id.clone(),
                            (component.period(), component.execution_time()),
                        );
                    }
                }

                let dual_components = self.dual_period_components.read().unwrap();
                let mut processed_dual_components = std::collections::HashSet::new();
                for (_component_id, component_ref) in dual_components.iter() {
                    if let Ok(component) = component_ref.lock() {
                        let base_name = component.get_component_name();
                        if processed_dual_components.insert(base_name) {
                            all_periods.insert(
                                component.get_component_name1(),
                                (component.period1(), component.execution_time1()),
                            );
                            all_periods.insert(
                                component.get_component_name2(),
                                (component.period2(), component.execution_time2()),
                            );
                        }
                    }
                }

                all_periods
            }

            // Note: calculate_new_harmonic_system must be implemented manually for each manager type
            // because different managers need different period options handling

            fn notify_components(&self, changes: &[(String, Duration)]) {
                let single_components = self.single_period_components.read().unwrap();
                let dual_components = self.dual_period_components.read().unwrap();

                for (component_id, new_period) in changes {
                    if let Some(component_ref) = single_components.get(component_id) {
                        if let Ok(mut component) = component_ref.lock() {
                            component.modify_period(*new_period);
                        }
                        continue;
                    }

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

        impl PeriodManager for $manager_type {
            fn run(&mut self) {
                loop {
                    if let Some(request) = self.request_queue_reader.read_queue() {
                        println!(
                            "Period manager received request from component: {}",
                            request.component_name
                        );

                        match self.handle_period_change(request.component_name, request.new_period)
                        {
                            Ok(()) => {
                                println!("Period change request processed successfully");
                            }
                            Err(e) => {
                                eprintln!("Period change request failed: {:?}", e);
                            }
                        }
                    } else {
                        std::thread::sleep(std::time::Duration::from_millis(10));
                    }
                }
            }

            fn handle_period_change(
                &mut self,
                component_id: String,
                new_period: Duration,
            ) -> Result<(), PeriodChangeError> {
                println!("\n=== Period Change Request ===");
                println!("Component: {}", component_id);
                println!("Requested period: {:?}", new_period);

                if new_period.is_zero() {
                    println!("Error: Invalid period (zero)");
                    return Err(PeriodChangeError::InvalidPeriod);
                }

                let single_components = self.single_period_components.read().unwrap();
                let dual_components = self.dual_period_components.read().unwrap();

                let exists = single_components.contains_key(&component_id)
                    || dual_components.contains_key(&component_id);
                drop(single_components);
                drop(dual_components);

                if !exists {
                    println!("Error: Component not found");
                    return Err(PeriodChangeError::ComponentNotFound);
                }

                println!("\nCalculating new harmonic period system...");
                let new_harmonic_periods =
                    match self.calculate_new_harmonic_system(&component_id, new_period) {
                        Some(periods) => periods,
                        None => {
                            println!("Error: Could not find valid harmonic period configuration");
                            return Err(PeriodChangeError::InvalidPeriod);
                        }
                    };

                println!("New period assignments:");
                for (comp_name, comp_period) in &new_harmonic_periods {
                    println!("  {}: {:?}", comp_name, comp_period);
                }

                let current_periods = self.get_all_component_periods();
                let new_period_map: HashMap<&String, Duration> =
                    new_harmonic_periods.iter().map(|(k, v)| (k, *v)).collect();

                // Build new periods map with execution times
                let mut periods_with_exec: HashMap<String, (Duration, Duration)> = HashMap::new();
                for (name, (old_period, exec_time)) in &current_periods {
                    let new_period = new_period_map.get(name).copied().unwrap_or(*old_period);
                    periods_with_exec.insert(name.clone(), (new_period, *exec_time));
                }

                println!("\nPerforming schedulability analysis...");
                if !self
                    .schedulability_strategy
                    .test_schedulability(&periods_with_exec, true)
                {
                    println!("Result: NOT SCHEDULABLE - period change rejected");
                    return Err(PeriodChangeError::NotSchedulable);
                }

                println!("Result: SCHEDULABLE - applying period changes");

                self.notify_components(&new_harmonic_periods);
                println!("=== Period Change Complete ===\n");
                Ok(())
            }

            fn get_component_period(&self, component_name: &str) -> Option<Duration> {
                let single_components = self.single_period_components.read().unwrap();
                if let Some(component_ref) = single_components.get(component_name) {
                    if let Ok(component) = component_ref.lock() {
                        return Some(component.period());
                    }
                }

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
                    let period_us = period.as_micros() as u64;
                    if period_us == 0 {
                        return Some(i32::MAX);
                    }
                    let max_period_us = 1_000_000u64;
                    Some(((max_period_us / period_us.max(1)).min(99) as i32).max(1))
                } else {
                    None
                }
            }
        }
    };
}

/// Basic implementation of PeriodManager with schedulability testing
pub struct BasicPeriodManager {
    single_period_components: RwLock<HashMap<String, Arc<Mutex<dyn PeriodBasedActiveComponent>>>>,
    dual_period_components: RwLock<HashMap<String, Arc<Mutex<dyn DualPeriodAsyncComponent>>>>,
    request_queue_reader: MultiSlotPortReader<PeriodChangeRequest>,
    request_queue_writer: Arc<MultiSlotPortWriter<PeriodChangeRequest>>,
    harmonic_strategy: ProportionalHarmonicStrategy,
    schedulability_strategy: RMSSchedulabilityStrategy,
}

// Generate all common methods for BasicPeriodManager
impl_period_manager_common!(
    BasicPeriodManager,
    dyn PeriodBasedActiveComponent,
    dyn DualPeriodAsyncComponent
);

impl BasicPeriodManager {
    pub fn new(queue_size: usize) -> Self {
        let request_port = MultiSlotPort::new(queue_size);
        Self {
            single_period_components: RwLock::new(HashMap::new()),
            dual_period_components: RwLock::new(HashMap::new()),
            request_queue_reader: request_port.reader(),
            request_queue_writer: Arc::new(request_port.writer()),
            harmonic_strategy: ProportionalHarmonicStrategy,
            schedulability_strategy: RMSSchedulabilityStrategy,
        }
    }

    fn calculate_new_harmonic_system(
        &self,
        requesting_component: &String,
        requested_period: Duration,
    ) -> Option<Vec<(String, Duration)>> {
        let current_periods = self.get_all_component_periods();
        let period_options = HashMap::new(); // Empty for BasicPeriodManager (no period options)
        self.harmonic_strategy.calculate_harmonic_periods(
            &current_periods,
            requesting_component,
            requested_period,
            &period_options,
        )
    }
}

pub struct StrictPeriodManager {
    single_period_components: RwLock<HashMap<String, Arc<Mutex<dyn PeriodStrictActiveComponent>>>>,
    dual_period_components:
        RwLock<HashMap<String, Arc<Mutex<dyn DualPeriodStrictActiveComponent>>>>,
    request_queue_reader: MultiSlotPortReader<PeriodChangeRequest>,
    request_queue_writer: Arc<MultiSlotPortWriter<PeriodChangeRequest>>,
    period_options: RwLock<HashMap<String, Arc<Vec<Duration>>>>, // Cached period options
    harmonic_strategy: StrictHarmonicStrategy,
    schedulability_strategy: StrictSchedulabilityStrategy,
}

// Generate all common methods for StrictPeriodManager
impl_period_manager_common!(
    StrictPeriodManager,
    dyn PeriodStrictActiveComponent,
    dyn DualPeriodStrictActiveComponent
);

impl StrictPeriodManager {
    pub fn new(queue_size: usize) -> Self {
        let request_port = MultiSlotPort::new(queue_size);
        Self {
            single_period_components: RwLock::new(HashMap::new()),
            dual_period_components: RwLock::new(HashMap::new()),
            request_queue_reader: request_port.reader(),
            request_queue_writer: Arc::new(request_port.writer()),
            period_options: RwLock::new(HashMap::new()),
            harmonic_strategy: StrictHarmonicStrategy,
            schedulability_strategy: StrictSchedulabilityStrategy,
        }
    }

    /// Get period options from all registered components
    fn get_all_period_options(&self) -> HashMap<String, Arc<Vec<Duration>>> {
        let mut all_options = HashMap::new();

        let single_components = self.single_period_components.read().unwrap();
        for (component_id, component_ref) in single_components.iter() {
            if let Ok(component) = component_ref.lock() {
                all_options.insert(component_id.clone(), component.get_period_options());
            }
        }

        let dual_components = self.dual_period_components.read().unwrap();
        let mut processed_dual_components = std::collections::HashSet::new();
        for (_component_id, component_ref) in dual_components.iter() {
            if let Ok(component) = component_ref.lock() {
                let base_name = component.get_component_name();
                if processed_dual_components.insert(base_name) {
                    all_options.insert(
                        component.get_component_name1(),
                        component.get_period_options1(),
                    );
                    all_options.insert(
                        component.get_component_name2(),
                        component.get_period_options2(),
                    );
                }
            }
        }

        all_options
    }

    /// Override calculate_new_harmonic_system to use period options from components
    /// This shadows the macro-generated method
    fn calculate_new_harmonic_system(
        &self,
        requesting_component: &String,
        requested_period: Duration,
    ) -> Option<Vec<(String, Duration)>> {
        let current_periods = self.get_all_component_periods();
        let period_options = self.get_all_period_options();
        self.harmonic_strategy.calculate_harmonic_periods(
            &current_periods,
            requesting_component,
            requested_period,
            &period_options,
        )
    }
}
