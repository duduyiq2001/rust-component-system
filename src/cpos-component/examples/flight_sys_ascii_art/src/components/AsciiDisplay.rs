use crate::components::FlightController::{FC_LAST_COMMAND, FC_LAST_DEGREE};
use crate::components::ManualControls::{LAST_COMMAND, LAST_DEGREE};
use crate::helpers::utilities::current_time;
use component_core::libs::component::{
    ActiveComponent::AsyncActiveComponent, BasicComponent::BasicComponent,
};
use component_core::libs::connector::DataPort::{DataPort, DataPortReader};
use component_core::libs::context::Context::Context;
use component_core::utilities::io::BasicComponentReadWrite::ComponentReader;
use std::sync::atomic::Ordering;

// With this:
unsafe impl Send for AsciiDisplay {}
unsafe impl Sync for AsciiDisplay {}

pub struct AsciiDisplay {
    display: FlightDisplayInterfaceStub,
    // Direct sensor readers for display
    sensor_alt_reader: DataPortReader<f32>,
    sensor_air_reader: DataPortReader<f32>,
}

// stubs
pub struct FlightDisplayInterfaceStub {
    message_buf_reader: DataPortReader<[char; 50]>,
}

// context generated for the display
pub struct AsciiDisplayContext<'a> {
    pub message_buf: &'a DataPort<[char; 50]>,
    pub sensor_alt_buf: &'a DataPort<f32>,
    pub sensor_air_buf: &'a DataPort<f32>,
}

// trait implementation
impl<'a> Context for AsciiDisplayContext<'a> {}

impl BasicComponent for AsciiDisplay {
    fn get_component_name(&self) -> String {
        "AsciiDisplay".to_string()
    }
}

impl AsciiDisplay {
    pub fn initialize(context: AsciiDisplayContext) -> Self {
        AsciiDisplay {
            display: FlightDisplayInterfaceStub {
                message_buf_reader: context.message_buf.reader(),
            },
            sensor_alt_reader: context.sensor_alt_buf.reader(),
            sensor_air_reader: context.sensor_air_buf.reader(),
        }
    }

    fn render_system(&self) {
        // Read sensor values directly
        let sensor_alt = self
            .sensor_alt_reader
            .read_value()
            .map(|v| *v)
            .unwrap_or(0.0);
        let sensor_air = self
            .sensor_air_reader
            .read_value()
            .map(|v| *v)
            .unwrap_or(0.0);

        // Read message from FlightController
        let mut velocity: f32 = 0.0;
        let mut altitude: f32 = 0.0;
        let mut angle: f32 = 0.0;

        if self.display.message_buf_reader.is_ready() {
            if let Some(value) = self.display.message_buf_reader.read_value() {
                let text: String = (*value).iter().collect();
                // Parse: "Velocity:  xxx.x Altitude:  xxx.x Angle: xx.x"
                if let Some(vel_start) = text.find("Velocity:") {
                    if let Some(alt_start) = text.find("Altitude:") {
                        let vel_str = text[vel_start + 9..alt_start].trim();
                        velocity = vel_str.parse().unwrap_or(0.0);
                    }
                }
                if let Some(alt_start) = text.find("Altitude:") {
                    if let Some(ang_start) = text.find("Angle:") {
                        let alt_str = text[alt_start + 9..ang_start].trim();
                        altitude = alt_str.parse().unwrap_or(0.0);
                    }
                }
                if let Some(ang_start) = text.find("Angle:") {
                    let ang_str = text[ang_start + 6..].trim();
                    angle = ang_str.parse().unwrap_or(0.0);
                }
            }
        }

        // Get last manual command for display
        let last_cmd = LAST_COMMAND.load(Ordering::SeqCst);
        let last_deg = f32::from_bits(LAST_DEGREE.load(Ordering::SeqCst));
        let manual_cmd_str = match last_cmd {
            1 => format!("Raise({:.1})", last_deg),
            2 => format!("Lower({:.1})", last_deg),
            _ => "None".to_string(),
        };

        // Get last FlightController command for display
        let fc_cmd = FC_LAST_COMMAND.load(Ordering::SeqCst);
        let fc_deg = f32::from_bits(FC_LAST_DEGREE.load(Ordering::SeqCst));
        let fc_cmd_str = match fc_cmd {
            1 => format!("Raise({:.2})", fc_deg),
            2 => format!("Lower({:.2})", fc_deg),
            3 => "GetAngle()".to_string(),
            _ => "None".to_string(),
        };

        let time = current_time();

        // Clear screen (ANSI escape code)
        print!("\x1B[2J\x1B[1;1H");

        println!("╔════════════════════════════════════════════════════════════════════════════════════╗");
        println!(
            "║              FLIGHT CONTROL SYSTEM - ASCII VISUALIZATION         Time: {:>5}      ║",
            time
        );
        println!("╠════════════════════════════════════════════════════════════════════════════════════╣");
        println!("║                                                                                    ║");
        println!(
            "║  ┌─────────────────────┐                          ┌─────────────────────┐         ║"
        );
        println!(
            "║  │   AIR DATA SENSOR   │                          │  ELEVATOR ACTUATOR  │         ║"
        );
        println!(
            "║  │                     │                          │                     │         ║"
        );
        println!(
            "║  │  altitude: {:>7.1} │                          │    angle: {:>+7.2}°  │         ║",
            sensor_alt, angle
        );
        println!(
            "║  │  airspeed: {:>7.1} │                          │                     │         ║",
            sensor_air
        );
        println!(
            "║  │                     │                          │   ┌─────────────┐   │         ║"
        );
        println!(
            "║  └──────────┬──────────┘                          │   │  {}  │   │         ║",
            Self::elevator_ascii(angle)
        );
        println!(
            "║             │                                     │   └─────────────┘   │         ║"
        );
        println!(
            "║             │ DataPort                            └─────────▲───────────┘         ║"
        );
        println!("║             │ [alt={:>6.1}]                                  │                     ║", sensor_alt);
        println!("║             │ [air={:>6.1}]                                  │                     ║", sensor_air);
        println!(
            "║             │                                               │ ProcedureCall       ║"
        );
        println!(
            "║             ▼                                               │ {:>18}  ║",
            fc_cmd_str
        );
        println!(
            "║  ┌──────────────────────────────────────────────────────────┤                     ║"
        );
        println!(
            "║  │                     FLIGHT CONTROLLER                    │                     ║"
        );
        println!(
            "║  │                                                          │                     ║"
        );
        println!(
            "║  │  Received:  altitude={:>7.1}  airspeed={:>7.1}          │                     ║",
            altitude, velocity
        );
        println!("║  │  Command:   elevator angle = {:>+6.2}°                    │                     ║", angle);
        println!(
            "║  │                                                          │                     ║"
        );
        println!(
            "║  └──────────────────────────────────────────────────────────┘                     ║"
        );
        println!(
            "║                                                             ▲                     ║"
        );
        println!(
            "║                                                             │ ProcedureCall       ║"
        );
        println!(
            "║                                                             │ {:>18}  ║",
            manual_cmd_str
        );
        println!(
            "║  ┌──────────────────────────────────────────────────────────┤                     ║"
        );
        println!(
            "║  │                     MANUAL CONTROLS                      │                     ║"
        );
        println!(
            "║  │                                                          │                     ║"
        );
        println!(
            "║  │  Last command: {:>12}                               │                     ║",
            manual_cmd_str
        );
        println!(
            "║  │  (input via stdin: r <deg>, l <deg>, g)                  │                     ║"
        );
        println!(
            "║  │                                                          │                     ║"
        );
        println!(
            "║  └──────────────────────────────────────────────────────────┘                     ║"
        );
        println!("║                                                                                    ║");
        println!("║  Connection Values:                                                                 ║");
        println!("║  DataPorts:                                                                         ║");
        println!(
            "║    sensor_alt_buf:  {:>10.1} ft                                                   ║",
            sensor_alt
        );
        println!(
            "║    sensor_air_buf:  {:>10.1} kts                                                  ║",
            sensor_air
        );
        println!("║    message_buf:     V:{:>7.1} A:{:>7.1} Angle:{:>6.1}                              ║", velocity, altitude, angle);
        println!("║  ProcedureCalls:                                                                    ║");
        println!(
            "║    FC -> Actuator:  {:>20}                                           ║",
            fc_cmd_str
        );
        println!(
            "║    Manual -> Act:   {:>20}                                           ║",
            manual_cmd_str
        );
        println!("║                                                                                    ║");
        println!("╚════════════════════════════════════════════════════════════════════════════════════╝");
        println!();
        println!("  Legend: DataPort ───▶  ProcedureCall ═══▶");
        println!();
        println!("  Commands: r <deg> (raise), l <deg> (lower), g (get angle) | Ctrl+C to exit");
        println!("  (Type command in terminal and press Enter)");
    }

    fn elevator_ascii(angle: f32) -> &'static str {
        if angle > 20.0 {
            "  ↑↑ NOSE UP "
        } else if angle > 5.0 {
            "   ↑ NOSE UP "
        } else if angle > -5.0 {
            "  ── LEVEL   "
        } else if angle > -20.0 {
            "   ↓ NOSE DN "
        } else {
            "  ↓↓ NOSE DN "
        }
    }
}

impl AsyncActiveComponent for AsciiDisplay {
    fn async_run(&self) -> Result<(), u8> {
        self.render_system();
        Ok(())
    }

    fn async_task(&self) -> Result<(), u8> {
        // No user input handling needed - just sleep
        std::thread::sleep(std::time::Duration::from_secs(10));
        Ok(())
    }
}
