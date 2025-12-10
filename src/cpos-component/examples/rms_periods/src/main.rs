mod AirDataSensor;
mod ElevatorActuator;
mod FlightController;
mod ManualController;

use component_core::libs::component::ActiveComponent::{
    DualPeriodAsyncComponent, PeriodBasedActiveComponent, PeriodManager,
};
use component_core::libs::component::BasicPeriodManager::BasicPeriodManager;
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
use ManualController::ManualController as MC;

fn main() {
    println!("=== RMS Period Management Example ===");
    println!("Initializing components with different periods...\n");

    // Create period manager with queue size 100
    let mut period_manager = BasicPeriodManager::new(100);

    // Initialize components with different periods
    // AirDataSensor: 10ms period, 2ms execution time
    let sensor_meta = MetaContext {
        name: "AirDataSensor".to_string(),
        period: Duration::from_millis(10),
        execution_time: Duration::from_millis(2),
    };
    let mut sensor = ADS::initialize(sensor_meta);

    // ElevatorActuator: 20ms period, 3ms execution time
    let actuator_meta = MetaContext {
        name: "ElevatorActuator".to_string(),
        period: Duration::from_millis(20),
        execution_time: Duration::from_millis(3),
    };
    let mut actuator = EA::initialize(actuator_meta);

    // FlightController: 50ms period, 10ms execution time
    let fc_meta = MetaContext {
        name: "FlightController".to_string(),
        period: Duration::from_millis(50),
        execution_time: Duration::from_millis(10),
    };
    let mut fc = FC::initialize(fc_meta);

    // ManualController: dual-period (100ms and 200ms), 5ms and 8ms execution times
    let manual_meta1 = MetaContext {
        name: "ManualController".to_string(),
        period: Duration::from_millis(100),
        execution_time: Duration::from_millis(5),
    };
    let manual_meta2 = MetaContext {
        name: "ManualController".to_string(),
        period: Duration::from_millis(200),
        execution_time: Duration::from_millis(8),
    };
    let mut manual = MC::initialize(manual_meta1, manual_meta2);

    // Wrap components in Arc<Mutex<>>
    let sensor_arc = Arc::new(Mutex::new(sensor));
    let actuator_arc = Arc::new(Mutex::new(actuator));
    let fc_arc = Arc::new(Mutex::new(fc));
    let manual_arc = Arc::new(Mutex::new(manual));

    // Register components with period manager
    println!("Registering components with period manager...");
    period_manager.register_single_period_component(sensor_arc.clone());
    period_manager.register_single_period_component(actuator_arc.clone());
    period_manager.register_single_period_component(fc_arc.clone());
    period_manager.register_dual_period_component(manual_arc.clone());

    // Get request writers and set them in components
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
    manual_arc
        .lock()
        .unwrap()
        .set_request_writer((*period_manager.get_request_writer()).clone());

    println!("Components registered successfully!\n");

    // Print initial periods and execution times
    println!("Initial component configurations:");
    {
        let sensor = sensor_arc.lock().unwrap();
        println!(
            "  AirDataSensor: period={:?}, execution_time={:?}",
            sensor.period(),
            sensor.execution_time()
        );
    }
    {
        let actuator = actuator_arc.lock().unwrap();
        println!(
            "  ElevatorActuator: period={:?}, execution_time={:?}",
            actuator.period(),
            actuator.execution_time()
        );
    }
    {
        let fc = fc_arc.lock().unwrap();
        println!(
            "  FlightController: period={:?}, execution_time={:?}",
            fc.period(),
            fc.execution_time()
        );
    }
    {
        let manual = manual_arc.lock().unwrap();
        println!(
            "  ManualController Part1: period={:?}, execution_time={:?}",
            manual.period1(),
            manual.execution_time1()
        );
        println!(
            "  ManualController Part2: period={:?}, execution_time={:?}",
            manual.period2(),
            manual.execution_time2()
        );
    }
    println!();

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

    println!("\n=== Interactive Period Change Demo ===");
    println!("Format: component_name:period_in_ms");
    println!("Example: AirDataSensor:15");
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

        // Parse input: component_name:period_ms
        let parts: Vec<&str> = input.split(':').collect();
        if parts.len() != 2 {
            println!("Invalid format. Use: component_name:period_in_ms");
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
            "ManualController" | "ManualController_part1" => {
                manual_arc
                    .lock()
                    .unwrap()
                    .request_period_change1(new_period);
                println!(
                    "Requested ManualController Part1 period change to {}ms",
                    period_ms
                );
            }
            "ManualController_part2" => {
                manual_arc
                    .lock()
                    .unwrap()
                    .request_period_change2(new_period);
                println!(
                    "Requested ManualController Part2 period change to {}ms",
                    period_ms
                );
            }
            _ => {
                println!("Unknown component: {}", component_name);
                println!("Available: AirDataSensor, ElevatorActuator, FlightController, ManualController_part1, ManualController_part2");
            }
        }
    }
}
