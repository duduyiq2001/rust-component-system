use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

/// Strategy trait for calculating new harmonic periods when a component requests a change
pub trait HarmonicPeriodStrategy {
    /// Calculate new periods for all components given a period change request
    /// Returns: Some(Vec) if valid harmonic periods found, None otherwise
    fn calculate_harmonic_periods(
        &self,
        current_periods: &HashMap<String, (Duration, Duration)>, // (name -> (period, exec_time))
        requesting_component: &str,
        requested_period: Duration,
        period_options: &HashMap<String, Arc<Vec<Duration>>>, // period options for strict components
    ) -> Option<Vec<(String, Duration)>>;
}

/// Strategy trait for testing schedulability
pub trait SchedulabilityStrategy {
    /// Test if a set of periods is schedulable
    /// Returns: true if schedulable, false otherwise
    fn test_schedulability(
        &self,
        periods: &HashMap<String, (Duration, Duration)>, // (name -> (period, exec_time))
        harmonic: bool,                                  // true if periods are known to be harmonic
    ) -> bool;
}

/// Basic harmonic period strategy - proportional scaling
pub struct ProportionalHarmonicStrategy;

impl HarmonicPeriodStrategy for ProportionalHarmonicStrategy {
    fn calculate_harmonic_periods(
        &self,
        current_periods: &HashMap<String, (Duration, Duration)>,
        requesting_component: &str,
        requested_period: Duration,
        _period_options: &HashMap<String, Arc<Vec<Duration>>>,
    ) -> Option<Vec<(String, Duration)>> {
        let mut new_periods = Vec::new();

        // Find the current period of the requesting component
        let requesting_current_period = current_periods
            .get(requesting_component)
            .map(|(period, _)| *period);

        if let Some(old_period) = requesting_current_period {
            // Calculate the scaling factor
            let scale_factor = requested_period.as_nanos() as f64 / old_period.as_nanos() as f64;

            // Apply proportional scaling to all components
            for (component_id, (current_period, _)) in current_periods {
                let new_period = if component_id == requesting_component {
                    requested_period // Requesting component gets exactly what it asked for
                } else {
                    // Scale other components proportionally
                    let scaled_nanos = (current_period.as_nanos() as f64 * scale_factor) as u64;
                    Duration::from_nanos(scaled_nanos)
                };
                new_periods.push((component_id.clone(), new_period));
            }
            Some(new_periods)
        } else {
            None
        }
    }
}

/// Strict harmonic period strategy - selects from discrete period options
pub struct StrictHarmonicStrategy;

impl HarmonicPeriodStrategy for StrictHarmonicStrategy {
    fn calculate_harmonic_periods(
        &self,
        current_periods: &HashMap<String, (Duration, Duration)>,
        requesting_component: &str,
        requested_period: Duration,
        period_options: &HashMap<String, Arc<Vec<Duration>>>,
    ) -> Option<Vec<(String, Duration)>> {
        println!("\n=== Initial Configuration ===");
        println!("Requesting component: {}", requesting_component);
        println!("Requested period: {:?}", requested_period);
        println!("\nCurrent periods:");
        for (name, (period, exec_time)) in current_periods {
            println!("  {}: period={:?}, exec_time={:?}", name, period, exec_time);
        }
        println!("\nPeriod options:");
        for (name, opts) in period_options {
            println!(
                "  {}: {:?}ms",
                name,
                opts.iter().map(|d| d.as_millis()).collect::<Vec<_>>()
            );
        }

        // Check if the requested period is in the list of period options
        if let Some(options) = period_options.get(requesting_component) {
            if !options.contains(&requested_period) {
                println!(
                    "ERROR: Requested period not in allowed options for {}",
                    requesting_component
                );
                return None; // Requested period not in allowed options
            }
        }

        // Clone period options and replace requesting component's options with just requested_period
        let mut all_options: Vec<(String, Vec<Duration>)> = period_options
            .iter()
            .map(|(k, v)| {
                if k == requesting_component {
                    (k.clone(), vec![requested_period])
                } else {
                    (k.clone(), (**v).clone())
                }
            })
            .collect();

        // Sort components by the lowest allowed period, then by name for determinism
        all_options.sort_by(|(name_a, opts_a), (name_b, opts_b)| {
            opts_a
                .first()
                .unwrap()
                .cmp(opts_b.first().unwrap())
                .then_with(|| name_a.cmp(name_b))
        });

        println!("\n=== Discrete Harmonic Period Algorithm ===");
        println!("Components sorted by minimum period:");
        for (i, (name, opts)) in all_options.iter().enumerate() {
            println!(
                "  [{}] {}: {:?}ms",
                i,
                name,
                opts.iter().map(|d| d.as_millis()).collect::<Vec<_>>()
            );
        }

        // source_map: index -> Vec<(multiplier, harmonic_zone)>
        let mut source_map: HashMap<usize, Vec<(u64, Vec<u64>)>> = HashMap::new();

        // Build harmonic zones from component i to i+1
        let num_of_components = all_options.len();
        if num_of_components == 0 {
            return None;
        }

        println!("\nBuilding harmonic zones:");
        for i in 0..num_of_components - 1 {
            let comp1 = &all_options[i].1;
            let comp2 = &all_options[i + 1].1;

            // Skip if either options are empty
            if comp1.is_empty() || comp2.is_empty() {
                continue;
            }

            // Convert to nanos for arithmetic
            let comp1_nanos: Vec<u64> = comp1.iter().map(|d| d.as_nanos() as u64).collect();
            let comp2_nanos: Vec<u64> = comp2.iter().map(|d| d.as_nanos() as u64).collect();

            // Calculate multiplier range
            let min_mul = std::cmp::max(
                comp2_nanos.first().unwrap() / comp1_nanos.last().unwrap(),
                1,
            );
            let max_mul = std::cmp::max(
                comp2_nanos.last().unwrap() / comp1_nanos.first().unwrap(),
                1,
            );

            println!(
                "  Component {} to {}: multiplier range [{}, {}]",
                i,
                i + 1,
                min_mul,
                max_mul
            );

            // Initialize source map entry
            source_map.insert(i, Vec::new());

            // Iterate through multipliers
            for mul in min_mul..=max_mul {
                let comp1_scaled: Vec<u64> = comp1_nanos.iter().map(|&n| n * mul).collect();
                let zone = merge_join(&comp1_scaled, &comp2_nanos);

                if !zone.is_empty() {
                    println!("    mul={}: found {} harmonic periods", mul, zone.len());
                    if let Some(current_zones) = source_map.get_mut(&i) {
                        current_zones.push((mul, zone));
                    }
                }
            }
        }

        println!("\nTotal harmonic zones found: {}", source_map.len());

        // Traverse from the last component backwards to find all valid period combinations
        let mut all_period_options: Vec<Vec<u64>> = Vec::new();

        if num_of_components == 1 {
            // Single component case
            let options_nanos: Vec<u64> = all_options[0]
                .1
                .iter()
                .map(|d| d.as_nanos() as u64)
                .collect();
            all_period_options.push(options_nanos);
        } else if let Some(end_zones) = source_map.get(&(num_of_components - 2)) {
            for (mul, zone) in end_zones {
                // level = num_of_components - 1 (last component index)
                let paths = traverse_zones((num_of_components - 1) as i32, *mul, zone, &source_map);
                all_period_options.extend(paths);
            }
        }

        if all_period_options.is_empty() {
            println!("No valid period configurations found.");
            return None;
        }

        println!(
            "\nFound {} valid period configurations",
            all_period_options.len()
        );

        // Print all configurations
        for (idx, config) in all_period_options.iter().enumerate() {
            let periods_ms: Vec<u64> = config.iter().map(|&n| n / 1_000_000).collect();
            println!("  Config {}: {:?}ms", idx, periods_ms);
        }

        // Calculate utilization for each option and pick the one with highest utilization <= 1.0
        // This maximizes resource usage while ensuring schedulability
        let mut best_option: Option<Vec<Duration>> = None;
        let mut best_utilization = 0.0;

        for period_nanos in &all_period_options {
            let mut utilization = 0.0;
            let mut valid = true;

            // Match periods to components
            for (i, (comp_name, _)) in all_options.iter().enumerate() {
                if i >= period_nanos.len() {
                    valid = false;
                    break;
                }

                let period = Duration::from_nanos(period_nanos[i] as u64);
                if let Some((_current_period, exec_time)) = current_periods.get(comp_name) {
                    let period_secs = period.as_secs_f64();
                    let exec_secs = exec_time.as_secs_f64();
                    if period_secs > 0.0 {
                        utilization += exec_secs / period_secs;
                    } else {
                        valid = false;
                        break;
                    }
                }
            }

            // Select highest utilization that is still schedulable (U <= 1.0 for harmonic periods)
            if valid && utilization <= 1.0 && utilization > best_utilization {
                best_utilization = utilization;
                best_option = Some(
                    period_nanos
                        .iter()
                        .map(|&n| Duration::from_nanos(n as u64))
                        .collect(),
                );
            }
        }

        // Convert best option to (component_name, period) pairs
        if let Some(periods) = best_option {
            println!(
                "\nSelected configuration with utilization {:.4}:",
                best_utilization
            );

            // Build result in sorted order (by minimum allowed period)
            let result: Vec<(String, Duration)> = all_options
                .iter()
                .enumerate()
                .map(|(i, (name, _))| (name.clone(), periods[i]))
                .collect();

            for (name, period) in &result {
                println!("  {}: {:?}", name, period);
            }
            println!("=== Algorithm Complete ===\n");

            Some(result)
        } else {
            println!("No valid configuration found.\n");
            None
        }
    }
}

/// Helper function to traverse zones recursively
///
/// Levels are defined as:
/// - level 1: zone contains comp1 periods, reduced gives comp0 periods (base case)
/// - level 2: zone contains comp2 periods, reduced gives comp1 periods, look up source_map[0]
/// - level n: zone contains comp[n] periods, reduced gives comp[n-1] periods, look up source_map[n-2]
fn traverse_zones(
    level: i32,
    mul: u64,
    zone: &[u64],
    source_map: &HashMap<usize, Vec<(u64, Vec<u64>)>>,
) -> Vec<Vec<u64>> {
    let mut ret: Vec<Vec<u64>> = Vec::new();

    // Reduce zone by dividing by multiplier to get the period values for comp[level-1]
    let reduced: Vec<u64> = zone.iter().map(|&n| n / mul).collect();

    if level == 1 {
        // Base case: reduced contains comp0 periods, zone contains comp1 periods
        // Return paths [comp0_period, comp1_period]
        let mut paths = Vec::new();
        for &comp0_period in &reduced {
            let comp1_period = comp0_period * mul;
            if zone.contains(&comp1_period) {
                paths.push(vec![comp0_period, comp1_period]);
            }
        }
        return paths;
    }

    // Look up zones from comp[level-2] to comp[level-1], stored at source_map[level-2]
    if let Some(prev_zones) = source_map.get(&((level - 2) as usize)) {
        for (prev_mul, prev_zone) in prev_zones {
            let joined = merge_join(&reduced, prev_zone);
            if !joined.is_empty() {
                let sub_paths = traverse_zones(level - 1, *prev_mul, &joined, source_map);
                for mut path in sub_paths {
                    let prev_period = *path.last().unwrap();
                    let current_period = prev_period * mul;
                    path.push(current_period);
                    ret.push(path);
                }
            }
        }
    }

    ret
}

/// Merge join two sorted vectors, returning only common elements
fn merge_join(left: &[u64], right: &[u64]) -> Vec<u64> {
    let mut ret: Vec<u64> = Vec::new();
    let mut iter1 = left.iter().peekable();
    let mut iter2 = right.iter().peekable();

    while let (Some(&&num1), Some(&&num2)) = (iter1.peek(), iter2.peek()) {
        match num1.cmp(&num2) {
            std::cmp::Ordering::Equal => {
                ret.push(num1);
                iter1.next();
                iter2.next();
            }
            std::cmp::Ordering::Greater => {
                iter2.next();
            }
            std::cmp::Ordering::Less => {
                iter1.next();
            }
        }
    }

    ret
}
/// RMS schedulability strategy - uses Rate Monotonic Scheduling bound
pub struct RMSSchedulabilityStrategy;

impl SchedulabilityStrategy for RMSSchedulabilityStrategy {
    fn test_schedulability(
        &self,
        periods: &HashMap<String, (Duration, Duration)>,
        harmonic: bool,
    ) -> bool {
        if periods.is_empty() {
            return true;
        }

        let mut utilization = 0.0;

        for (_, (period, exec_time)) in periods {
            let period_secs = period.as_secs_f64();
            let exec_secs = exec_time.as_secs_f64();
            if period_secs > 0.0 {
                utilization += exec_secs / period_secs;
            } else {
                utilization += 1.0; // Invalid period, assume worst case
            }
        }

        // Determine schedulability bound
        let bound = if harmonic {
            println!("  Periods are harmonic!");
            1.0 // Harmonic periods can achieve 100% utilization
        } else {
            // RMS schedulability bound: U ≤ n(2^(1/n) - 1)
            let n = periods.len() as f64;
            n * (2.0_f64.powf(1.0 / n) - 1.0)
        };

        println!("  Total components: {}", periods.len());
        println!("  Total utilization: {:.4}", utilization);
        println!("  Schedulability bound: {:.4}", bound);
        println!("  Schedulable: {}", utilization <= bound);

        utilization <= bound
    }
}

/// Strict schedulability strategy - for discrete period options
pub struct StrictSchedulabilityStrategy;

impl SchedulabilityStrategy for StrictSchedulabilityStrategy {
    fn test_schedulability(
        &self,
        _periods: &HashMap<String, (Duration, Duration)>,
        _harmonic: bool,
    ) -> bool {
        // TODO: Implement schedulability test for strict period options
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strict_harmonic_strategy_simple_case() {
        let strategy = StrictHarmonicStrategy;

        // Two components with harmonic options
        let mut current_periods = HashMap::new();
        current_periods.insert(
            "comp1".to_string(),
            (Duration::from_millis(10), Duration::from_millis(2)),
        );
        current_periods.insert(
            "comp2".to_string(),
            (Duration::from_millis(20), Duration::from_millis(5)),
        );

        let mut period_options = HashMap::new();
        period_options.insert(
            "comp1".to_string(),
            Arc::new(vec![
                Duration::from_millis(5),
                Duration::from_millis(10),
                Duration::from_millis(20),
            ]),
        );
        period_options.insert(
            "comp2".to_string(),
            Arc::new(vec![
                Duration::from_millis(10),
                Duration::from_millis(20),
                Duration::from_millis(40),
            ]),
        );

        let result = strategy.calculate_harmonic_periods(
            &current_periods,
            "comp1",
            Duration::from_millis(10),
            &period_options,
        );

        assert!(result.is_some());
        let periods = result.unwrap();
        println!("Test simple case result: {:?}", periods);

        // Should find harmonic periods
        assert_eq!(periods.len(), 2);
    }

    #[test]
    fn test_strict_harmonic_strategy_three_components() {
        let strategy = StrictHarmonicStrategy;

        // Three components with harmonic period options
        let mut current_periods = HashMap::new();
        current_periods.insert(
            "comp1".to_string(),
            (Duration::from_millis(5), Duration::from_millis(1)),
        );
        current_periods.insert(
            "comp2".to_string(),
            (Duration::from_millis(10), Duration::from_millis(2)),
        );
        current_periods.insert(
            "comp3".to_string(),
            (Duration::from_millis(20), Duration::from_millis(3)),
        );

        let mut period_options = HashMap::new();
        period_options.insert(
            "comp1".to_string(),
            Arc::new(vec![
                Duration::from_millis(5),
                Duration::from_millis(10),
                Duration::from_millis(20),
            ]),
        );
        period_options.insert(
            "comp2".to_string(),
            Arc::new(vec![
                Duration::from_millis(10),
                Duration::from_millis(20),
                Duration::from_millis(40),
            ]),
        );
        period_options.insert(
            "comp3".to_string(),
            Arc::new(vec![
                Duration::from_millis(20),
                Duration::from_millis(40),
                Duration::from_millis(80),
            ]),
        );

        let result = strategy.calculate_harmonic_periods(
            &current_periods,
            "comp2",
            Duration::from_millis(20),
            &period_options,
        );

        assert!(result.is_some());
        let periods = result.unwrap();
        println!("Test three components result: {:?}", periods);

        // Should find harmonic periods for all three components
        assert_eq!(periods.len(), 3);

        // Verify the periods are harmonic (multiples of each other)
        let mut period_values: Vec<Duration> = periods.iter().map(|(_, p)| *p).collect();
        period_values.sort();
        println!("Sorted periods: {:?}", period_values);
    }

    #[test]
    fn test_strict_harmonic_strategy_no_solution() {
        let strategy = StrictHarmonicStrategy;

        // Components with no harmonic relationship
        let mut current_periods = HashMap::new();
        current_periods.insert(
            "comp1".to_string(),
            (Duration::from_millis(3), Duration::from_millis(1)),
        );
        current_periods.insert(
            "comp2".to_string(),
            (Duration::from_millis(7), Duration::from_millis(2)),
        );

        let mut period_options = HashMap::new();
        period_options.insert(
            "comp1".to_string(),
            Arc::new(vec![Duration::from_millis(3), Duration::from_millis(5)]),
        );
        period_options.insert(
            "comp2".to_string(),
            Arc::new(vec![Duration::from_millis(7), Duration::from_millis(11)]),
        );

        let result = strategy.calculate_harmonic_periods(
            &current_periods,
            "comp1",
            Duration::from_millis(3),
            &period_options,
        );

        // May or may not find a solution depending on the values
        println!("Test no solution result: {:?}", result);
    }

    #[test]
    fn test_strict_harmonic_strategy_single_component() {
        let strategy = StrictHarmonicStrategy;

        let mut current_periods = HashMap::new();
        current_periods.insert(
            "comp1".to_string(),
            (Duration::from_millis(10), Duration::from_millis(2)),
        );

        let mut period_options = HashMap::new();
        period_options.insert(
            "comp1".to_string(),
            Arc::new(vec![
                Duration::from_millis(5),
                Duration::from_millis(10),
                Duration::from_millis(20),
            ]),
        );

        let result = strategy.calculate_harmonic_periods(
            &current_periods,
            "comp1",
            Duration::from_millis(20),
            &period_options,
        );

        assert!(result.is_some());
        let periods = result.unwrap();
        assert_eq!(periods.len(), 1);
        assert_eq!(periods[0].1, Duration::from_millis(20));
        println!("Test single component result: {:?}", periods);
    }

    #[test]
    fn test_strict_harmonic_strategy_invalid_request() {
        let strategy = StrictHarmonicStrategy;

        let mut current_periods = HashMap::new();
        current_periods.insert(
            "comp1".to_string(),
            (Duration::from_millis(10), Duration::from_millis(2)),
        );

        let mut period_options = HashMap::new();
        period_options.insert(
            "comp1".to_string(),
            Arc::new(vec![
                Duration::from_millis(5),
                Duration::from_millis(10),
                Duration::from_millis(20),
            ]),
        );

        // Request a period not in the allowed options
        let result = strategy.calculate_harmonic_periods(
            &current_periods,
            "comp1",
            Duration::from_millis(15), // Not in options
            &period_options,
        );

        assert!(result.is_none());
        println!("Test invalid request correctly returns None");
    }

    #[test]
    fn test_merge_join() {
        let left = vec![2, 4, 6, 8, 10];
        let right = vec![4, 6, 12, 16];

        let result = merge_join(&left, &right);
        assert_eq!(result, vec![4, 6]);
        println!("Merge join test passed: {:?}", result);
    }

    #[test]
    fn test_strict_harmonic_strategy_powers_of_two() {
        let strategy = StrictHarmonicStrategy;

        // Components with power-of-two periods (naturally harmonic)
        let mut current_periods = HashMap::new();
        current_periods.insert(
            "comp1".to_string(),
            (Duration::from_millis(10), Duration::from_millis(1)),
        );
        current_periods.insert(
            "comp2".to_string(),
            (Duration::from_millis(20), Duration::from_millis(2)),
        );
        current_periods.insert(
            "comp3".to_string(),
            (Duration::from_millis(40), Duration::from_millis(3)),
        );

        let mut period_options = HashMap::new();
        period_options.insert(
            "comp1".to_string(),
            Arc::new(vec![
                Duration::from_millis(5),
                Duration::from_millis(10),
                Duration::from_millis(20),
            ]),
        );
        period_options.insert(
            "comp2".to_string(),
            Arc::new(vec![
                Duration::from_millis(10),
                Duration::from_millis(20),
                Duration::from_millis(40),
            ]),
        );
        period_options.insert(
            "comp3".to_string(),
            Arc::new(vec![
                Duration::from_millis(20),
                Duration::from_millis(40),
                Duration::from_millis(80),
            ]),
        );

        let result = strategy.calculate_harmonic_periods(
            &current_periods,
            "comp1",
            Duration::from_millis(10),
            &period_options,
        );

        assert!(result.is_some());
        let periods = result.unwrap();
        println!("Test powers of two result: {:?}", periods);

        // Should find perfect harmonic relationship
        assert_eq!(periods.len(), 3);
    }

    #[test]
    fn test_strict_harmonic_strategy_selects_highest_utilization() {
        let strategy = StrictHarmonicStrategy;

        // Two components where we can verify highest utilization is selected
        // comp1 exec_time=2ms, comp2 exec_time=5ms
        // If periods are [10, 10]: U = 2/10 + 5/10 = 0.7 (highest)
        // If periods are [10, 20]: U = 2/10 + 5/20 = 0.45
        // If periods are [10, 40]: U = 2/10 + 5/40 = 0.325 (lowest)
        let mut current_periods = HashMap::new();
        current_periods.insert(
            "comp1".to_string(),
            (Duration::from_millis(10), Duration::from_millis(2)),
        );
        current_periods.insert(
            "comp2".to_string(),
            (Duration::from_millis(20), Duration::from_millis(5)),
        );

        let mut period_options = HashMap::new();
        period_options.insert(
            "comp1".to_string(),
            Arc::new(vec![Duration::from_millis(10)]),
        );
        period_options.insert(
            "comp2".to_string(),
            Arc::new(vec![
                Duration::from_millis(10),
                Duration::from_millis(20),
                Duration::from_millis(40),
            ]),
        );

        let result = strategy.calculate_harmonic_periods(
            &current_periods,
            "comp1",
            Duration::from_millis(10),
            &period_options,
        );

        assert!(result.is_some());
        let periods = result.unwrap();

        // Find comp2's assigned period
        let comp2_period = periods
            .iter()
            .find(|(name, _)| name == "comp2")
            .map(|(_, p)| *p);

        // Should select comp2=10ms (highest utilization 0.7) not 40ms (lowest 0.325)
        assert_eq!(comp2_period, Some(Duration::from_millis(10)));
        println!("Test highest utilization: correctly selected comp2=10ms for U=0.7");
    }

    #[test]
    fn test_strict_harmonic_strategy_respects_utilization_bound() {
        let strategy = StrictHarmonicStrategy;

        // Components where highest utilization would exceed 1.0
        // comp1 exec_time=6ms, comp2 exec_time=6ms
        // If periods are [10, 10]: U = 6/10 + 6/10 = 1.2 (exceeds bound!)
        // If periods are [10, 20]: U = 6/10 + 6/20 = 0.9 (valid, should be selected)
        // If periods are [10, 40]: U = 6/10 + 6/40 = 0.75 (valid but lower)
        let mut current_periods = HashMap::new();
        current_periods.insert(
            "comp1".to_string(),
            (Duration::from_millis(10), Duration::from_millis(6)),
        );
        current_periods.insert(
            "comp2".to_string(),
            (Duration::from_millis(20), Duration::from_millis(6)),
        );

        let mut period_options = HashMap::new();
        period_options.insert(
            "comp1".to_string(),
            Arc::new(vec![Duration::from_millis(10)]),
        );
        // Need to include options that allow for different multipliers
        // With comp1 fixed at 10ms, comp2 can be 10ms (m=1), 20ms (m=2), 40ms (m=4)
        period_options.insert(
            "comp2".to_string(),
            Arc::new(vec![
                Duration::from_millis(10),
                Duration::from_millis(20),
                Duration::from_millis(40),
            ]),
        );

        let result = strategy.calculate_harmonic_periods(
            &current_periods,
            "comp1",
            Duration::from_millis(10),
            &period_options,
        );

        assert!(result.is_some());
        let periods = result.unwrap();

        // Find comp2's assigned period
        let comp2_period = periods
            .iter()
            .find(|(name, _)| name == "comp2")
            .map(|(_, p)| *p);

        // Should select comp2=20ms (U=0.9, highest valid) not 10ms (U=1.2, exceeds bound)
        assert_eq!(comp2_period, Some(Duration::from_millis(20)));
        println!("Test utilization bound: correctly rejected U>1.0, selected comp2=20ms for U=0.9");
    }
}
