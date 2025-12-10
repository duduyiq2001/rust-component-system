use crate::components::ElevatorActuator::{
    ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs,
};
use crate::components::FlightController::ElevatorActuatorInterfaceStub;
use component_core::libs::component::{
    ActiveComponent::AsyncActiveComponent, BasicComponent::BasicComponent,
};
use component_core::libs::connector::ProcedureCall::{StubManager, StubManagerTrait};
use component_core::libs::context::Context::Context;
use component_core::libs::faucet::BasicStub::BasicStub;
use std::io::{stdin, BufRead, BufReader};
use std::sync::atomic::{AtomicU8, Ordering};

// With this:
unsafe impl Send for ManualControls {}
unsafe impl Sync for ManualControls {}

// Shared state for tracking last command (for display)
pub static LAST_COMMAND: AtomicU8 = AtomicU8::new(0); // 0=none, 1=raise, 2=lower
pub static LAST_DEGREE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub struct ManualControls {
    actuator: StubManager<ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs>,
}

// context generated for the manual controls
pub struct ManualControlsContext {
    pub actuator:
        StubManager<ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs>,
}

// trait implementation
impl Context for ManualControlsContext {}

impl BasicComponent for ManualControls {
    fn get_component_name(&self) -> String {
        "ManualControls".to_string()
    }
}

// stub implementations
impl BasicStub for ManualControls {}

// Note: StubManagerTrait is implemented in FlightController.rs

impl ElevatorActuatorInterfaceStub for ManualControls {
    fn get_angle(&self) -> f32 {
        if let ElevatorActuatorInterfaceResultArgs::GetAngle(result) = self
            .actuator
            .dispatch(ElevatorActuatorInterfaceCallArgs::GetAngle {})
        {
            result
        } else {
            0.0
        }
    }
    fn raise(&self, degree: f32) -> Result<(), u8> {
        // Track this command for display
        LAST_COMMAND.store(1, Ordering::SeqCst);
        LAST_DEGREE.store(degree.to_bits(), Ordering::SeqCst);

        if let ElevatorActuatorInterfaceResultArgs::Raise(result) = self
            .actuator
            .dispatch(ElevatorActuatorInterfaceCallArgs::Raise { degree })
        {
            result
        } else {
            Err(1)
        }
    }
    fn lower(&self, degree: f32) -> Result<(), u8> {
        // Track this command for display
        LAST_COMMAND.store(2, Ordering::SeqCst);
        LAST_DEGREE.store(degree.to_bits(), Ordering::SeqCst);

        if let ElevatorActuatorInterfaceResultArgs::Lower(result) = self
            .actuator
            .dispatch(ElevatorActuatorInterfaceCallArgs::Lower { degree })
        {
            result
        } else {
            Err(1)
        }
    }
}

impl ManualControls {
    pub fn initialize(context: ManualControlsContext) -> Self {
        ManualControls {
            actuator: context.actuator,
        }
    }

    fn process_input(&self) {
        // Prompt is shown by AsciiDisplay, just wait for input
        let input = async_take_input();
        let parts: Vec<&str> = input.split_whitespace().collect();

        if parts.is_empty() {
            return;
        }

        match parts[0] {
            "r" | "R" => {
                if parts.len() > 1 {
                    if let Ok(degree) = parts[1].parse::<f32>() {
                        match self.raise(degree) {
                            Ok(()) => eprintln!("  ✓ Raised elevator by {} degrees", degree),
                            Err(_) => eprintln!("  ✗ Failed to raise elevator"),
                        }
                    } else {
                        eprintln!("  ✗ Invalid degree value");
                    }
                } else {
                    eprintln!("  ✗ Usage: r <degree>");
                }
            }
            "l" | "L" => {
                if parts.len() > 1 {
                    if let Ok(degree) = parts[1].parse::<f32>() {
                        match self.lower(degree) {
                            Ok(()) => eprintln!("  ✓ Lowered elevator by {} degrees", degree),
                            Err(_) => eprintln!("  ✗ Failed to lower elevator"),
                        }
                    } else {
                        eprintln!("  ✗ Invalid degree value");
                    }
                } else {
                    eprintln!("  ✗ Usage: l <degree>");
                }
            }
            "g" | "G" => {
                let angle = self.get_angle();
                eprintln!("  Current elevator angle: {:.2}°", angle);
            }
            _ => {
                eprintln!("  ✗ Unknown command: {}", parts[0]);
            }
        }
    }
}

fn async_take_input() -> String {
    let mut stdin = BufReader::new(stdin());
    let mut input = String::new();
    stdin.read_line(&mut input).expect("Failed to read line");
    input.trim().to_string()
}

impl AsyncActiveComponent for ManualControls {
    fn async_run(&self) -> Result<(), u8> {
        // Nothing to do in run - display is handled by AsciiDisplay
        Ok(())
    }

    fn async_task(&self) -> Result<(), u8> {
        // Handle user input
        self.process_input();
        Ok(())
    }
}
