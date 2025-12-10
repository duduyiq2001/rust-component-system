mod AirDataSensor;
mod ElevatorActuator;
mod FlightController;

use component_core::libs::component::ActiveComponent::{PeriodBasedActiveComponent, PeriodManager};
use component_core::libs::component::BasicPeriodManager::StrictPeriodManager;
use component_core::libs::context::Context::MetaContext;
use component_core::utilities::deployer::BasicDeployer::BasicDeployer;
use component_core::utilities::deployer::PreciseMultithreadDeployer::PreciseMultithreadDeployer;
use std::io::{self, Write};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use AirDataSensor::AirDataSensor as ADS;
use ElevatorActuator::ElevatorActuator as EA;
use FlightController::FlightController as FC;

fn main() {
    println!("=== Strict RMS Period Management Example ===");
    println!("Using discrete harmonic period selection algorithm\n");

    // Create STRICT period manager with queue size 100
    let mut period_manager = StrictPeriodManager::new(100);

    // Define discrete period options for each component (must be sorted)
    // These represent hardware/system constraints on allowed periods

    // AirDataSensor: fastest component, options 2ms, 5ms, 10ms, 20ms
    // Note: 2ms with exec_time=2ms gives 100% utilization - unschedulable with other components!
    let sensor_options = vec![
        Duration::from_millis(2),
        Duration::from_millis(5),
        Duration::from_millis(10),
        Duration::from_millis(20),
    ];
    let sensor_meta = MetaContext {
        name: "AirDataSensor".to_string(),
        period: Duration::from_millis(10), // Initial period
        execution_time: Duration::from_millis(2),
    };
    let sensor = ADS::initialize(sensor_meta, sensor_options.clone());

    // ElevatorActuator: medium speed, options 10ms, 20ms, 40ms
    let actuator_options = vec![
        Duration::from_millis(10),
        Duration::from_millis(20),
        Duration::from_millis(40),
    ];
    let actuator_meta = MetaContext {
        name: "ElevatorActuator".to_string(),
        period: Duration::from_millis(20), // Initial period
        execution_time: Duration::from_millis(3),
    };
    let actuator = EA::initialize(actuator_meta, actuator_options.clone());

    // FlightController: slower component, options 20ms, 40ms, 80ms
    let fc_options = vec![
        Duration::from_millis(20),
        Duration::from_millis(40),
        Duration::from_millis(80),
    ];
    let fc_meta = MetaContext {
        name: "FlightController".to_string(),
        period: Duration::from_millis(40), // Initial period
        execution_time: Duration::from_millis(5),
    };
    let fc = FC::initialize(fc_meta, fc_options.clone());

    // Wrap components in Arc<Mutex<>>
    let sensor_arc = Arc::new(Mutex::new(sensor));
    let actuator_arc = Arc::new(Mutex::new(actuator));
    let fc_arc = Arc::new(Mutex::new(fc));

    // Register components with period manager
    println!("Registering components with StrictPeriodManager...");
    period_manager.register_single_period_component(sensor_arc.clone());
    period_manager.register_single_period_component(actuator_arc.clone());
    period_manager.register_single_period_component(fc_arc.clone());

    // Set request writers
    sensor_arc
        .lock()
        .unwrap()
        .set_request_writer((*period_manager.get_request_writer()).clone());
    actuator_arc
        .lock()
        .unwrap()
        .set_request_writer((*period_manager.get_request_writer()).clone());
    fc_arc
        .lock()
        .unwrap()
        .set_request_writer((*period_manager.get_request_writer()).clone());

    println!("Components registered successfully!\n");

    // Print initial configuration
    println!("=== Initial Component Configuration ===");
    println!("Component           | Period  | Exec Time | Period Options");
    println!("--------------------|---------|-----------|------------------");
    {
        let sensor = sensor_arc.lock().unwrap();
        println!(
            "AirDataSensor       | {:>5}ms | {:>7}ms | {:?}",
            sensor.period().as_millis(),
            sensor.execution_time().as_millis(),
            sensor_options
                .iter()
                .map(|d| d.as_millis())
                .collect::<Vec<_>>()
        );
    }
    {
        let actuator = actuator_arc.lock().unwrap();
        println!(
            "ElevatorActuator    | {:>5}ms | {:>7}ms | {:?}",
            actuator.period().as_millis(),
            actuator.execution_time().as_millis(),
            actuator_options
                .iter()
                .map(|d| d.as_millis())
                .collect::<Vec<_>>()
        );
    }
    {
        let fc = fc_arc.lock().unwrap();
        println!(
            "FlightController    | {:>5}ms | {:>7}ms | {:?}",
            fc.period().as_millis(),
            fc.execution_time().as_millis(),
            fc_options.iter().map(|d| d.as_millis()).collect::<Vec<_>>()
        );
    }
    println!();

    // Calculate initial utilization
    let initial_u = {
        let s = sensor_arc.lock().unwrap();
        let a = actuator_arc.lock().unwrap();
        let f = fc_arc.lock().unwrap();
        let u = s.execution_time().as_secs_f64() / s.period().as_secs_f64()
            + a.execution_time().as_secs_f64() / a.period().as_secs_f64()
            + f.execution_time().as_secs_f64() / f.period().as_secs_f64();
        u
    };
    println!("Initial CPU Utilization: {:.2}%\n", initial_u * 100.0);

    // Start period manager in a separate thread
    thread::spawn(move || {
        period_manager.run();
    });

    // Deploy components using PreciseMultithreadDeployer
    let sensor_deploy = sensor_arc.clone();
    let actuator_deploy = actuator_arc.clone();
    let fc_deploy = fc_arc.clone();

    thread::spawn(move || {
        let mut deployer = PreciseMultithreadDeployer::new();
        deployer.add_component(sensor_deploy);
        deployer.add_component(actuator_deploy);
        deployer.add_component(fc_deploy);
        deployer.deploy();
    });

    println!("=== Interactive Period Change Demo ===");
    println!("The algorithm will find harmonic periods from discrete options.");
    println!();
    println!("Format: component_name:period_in_ms");
    println!("Example: AirDataSensor:5");
    println!();
    println!("Valid period options:");
    println!("  AirDataSensor:    2, 5, 10, 20 ms  (try 2ms - it's unschedulable!)");
    println!("  ElevatorActuator: 10, 20, 40 ms");
    println!("  FlightController: 20, 40, 80 ms");
    println!();
    println!("Enter 'quit' to exit\n");

    // Interactive loop
    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        if input == "quit" {
            println!("Exiting...");
            break;
        }

        if input == "status" {
            // Print current status
            println!("\n=== Current Component Status ===");
            {
                let sensor = sensor_arc.lock().unwrap();
                println!("AirDataSensor:    {:?}", sensor.period());
            }
            {
                let actuator = actuator_arc.lock().unwrap();
                println!("ElevatorActuator: {:?}", actuator.period());
            }
            {
                let fc = fc_arc.lock().unwrap();
                println!("FlightController: {:?}", fc.period());
            }
            println!();
            continue;
        }

        // Parse input: component_name:period_ms
        let parts: Vec<&str> = input.split(':').collect();
        if parts.len() != 2 {
            println!("Invalid format. Use: component_name:period_in_ms (or 'status' or 'quit')");
            continue;
        }

        let component_name = parts[0];
        let period_ms: u64 = match parts[1].parse() {
            Ok(val) => val,
            Err(_) => {
                println!("Invalid period value. Must be a positive number.");
                continue;
            }
        };

        let new_period = Duration::from_millis(period_ms);

        // Request period change based on component name
        match component_name {
            "AirDataSensor" => {
                sensor_arc.lock().unwrap().request_period_change(new_period);
                println!("Requested AirDataSensor period change to {}ms", period_ms);
            }
            "ElevatorActuator" => {
                actuator_arc
                    .lock()
                    .unwrap()
                    .request_period_change(new_period);
                println!(
                    "Requested ElevatorActuator period change to {}ms",
                    period_ms
                );
            }
            "FlightController" => {
                fc_arc.lock().unwrap().request_period_change(new_period);
                println!(
                    "Requested FlightController period change to {}ms",
                    period_ms
                );
            }
            _ => {
                println!("Unknown component: {}", component_name);
                println!("Available: AirDataSensor, ElevatorActuator, FlightController");
            }
        }

        // Give some time for the period manager to process
        thread::sleep(Duration::from_millis(100));
    }
}
