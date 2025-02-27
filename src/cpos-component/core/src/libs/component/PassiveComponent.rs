use super::BasicComponent::BasicComponent;
/**
 * 
 * 
 * 
use std::sync::{Arc, Mutex};

fn main() {
    // Create our passive component
    let actuator = ElevatorActuator::new();

    // Wrap it in Arc<Mutex> for multi-threaded sharing
    let shared_actuator = Arc::new(Mutex::new(actuator));

    // We'll spawn multiple "active" threads that each get access
    for i in 0..3 {
        let actuator_clone = Arc::clone(&shared_actuator);

        std::thread::spawn(move || {
            // Lock the mutex before accessing the shared state
            let mut actuator_ref = actuator_clone.lock().unwrap();
            // Mutate the shared state
            actuator_ref.raise(10.0 * (i as f32 + 1.0));
            println!("Thread {}: angle is now {}", i, actuator_ref.get_angle());
            // Mutex is unlocked here when `actuator_ref` goes out of scope
        });
    }

    // Wait so we can see threads finish
    std::thread::sleep(std::time::Duration::from_secs(1));
}

 */

pub trait PassiveComponent: BasicComponent {
    
}
