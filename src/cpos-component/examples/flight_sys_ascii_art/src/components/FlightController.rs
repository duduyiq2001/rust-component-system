use crate::components::ElevatorActuator::{
    ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs,
};
use crate::helpers::conversion::string_to_fixed_array;
use component_core::libs::component::{
    ActiveComponent::ActiveComponent, BasicComponent::BasicComponent,
};
use component_core::libs::connector::DataPort::{DataPort, DataPortReader, DataPortWriter};
use component_core::libs::connector::ProcedureCall::{StubManager, StubManagerTrait};
use component_core::libs::context::Context::Context;
use component_core::libs::faucet::BasicStub::BasicStub;
use component_core::utilities::io::BasicComponentReadWrite::{ComponentReader, ComponentWriter};
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};

// Shared state for tracking FlightController's last ProcedureCall (for display)
pub static FC_LAST_COMMAND: AtomicU8 = AtomicU8::new(0); // 0=none, 1=raise, 2=lower, 3=getangle
pub static FC_LAST_DEGREE: AtomicU32 = AtomicU32::new(0);

// attribute struct
pub struct FlightController {
    fd_if: FlightDisplayInterface,
    sensor: AirDataSensorInterfaceStub,
    actuator: StubManager<ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs>,
}

pub struct FlightControllerContext<'a> {
    pub message_buf: &'a DataPort<[char; 50]>,
    pub alt_buf: &'a DataPort<f32>,
    pub air_buf: &'a DataPort<f32>,
    pub actuator:
        StubManager<ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs>,
}

pub struct FlightDisplayInterface {
    message_buf: DataPortWriter<[char; 50]>,
}

// stubs
struct AirDataSensorInterfaceStub {
    alt_buf_reader: DataPortReader<f32>,
    air_buf_reader: DataPortReader<f32>,
}

pub trait ElevatorActuatorInterfaceStub: BasicStub {
    fn get_angle(&self) -> f32;
    fn raise(&self, degree: f32) -> Result<(), u8>;
    fn lower(&self, degree: f32) -> Result<(), u8>;
}

// Trait implementations
impl<'a> Context for FlightControllerContext<'a> {}

impl BasicComponent for FlightController {
    fn get_component_name(&self) -> String {
        "FlightController".to_string()
    }
}

impl StubManagerTrait<ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs>
    for StubManager<ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs>
{
    fn dispatch(
        &self,
        call_args: ElevatorActuatorInterfaceCallArgs,
    ) -> ElevatorActuatorInterfaceResultArgs {
        match call_args {
            ElevatorActuatorInterfaceCallArgs::GetAngle {} => {
                // write to port
                self.writechannel.write_value(call_args);
                // wait for results
                eprintln!("waiting for response from elevatoractuator");
                while !self.readchannel.is_ready() {}
                if let Some(result) = self.readchannel.read_value() {
                    // making sure result is the correct type
                    if let ElevatorActuatorInterfaceResultArgs::GetAngle(_) = *result {
                        self.readchannel.reset();
                        (*result).clone()
                    } else {
                        eprint!("reading wrong result type");
                        self.readchannel.reset();
                        ElevatorActuatorInterfaceResultArgs::None
                    }
                } else {
                    eprint!("reading empty result type");
                    self.readchannel.reset();
                    ElevatorActuatorInterfaceResultArgs::None
                }
            }
            ElevatorActuatorInterfaceCallArgs::Lower { degree: _ } => {
                // write to port
                self.writechannel.write_value(call_args);
                // wait for results
                eprintln!("waiting for response from elevatoractuator");
                while !self.readchannel.is_ready() {}
                if let Some(result) = self.readchannel.read_value() {
                    // making sure result is the correct type
                    if let ElevatorActuatorInterfaceResultArgs::Lower(_) = *result {
                        self.readchannel.reset();
                        (*result).clone()
                    } else {
                        eprint!("reading wrong result type");
                        self.readchannel.reset();
                        ElevatorActuatorInterfaceResultArgs::None
                    }
                } else {
                    eprint!("reading empty result type");
                    self.readchannel.reset();
                    ElevatorActuatorInterfaceResultArgs::None
                }
            }
            ElevatorActuatorInterfaceCallArgs::Raise { degree: _ } => {
                // write to port
                self.writechannel.write_value(call_args);
                // wait for results
                eprintln!("waiting for response from elevatoractuator");
                while !self.readchannel.is_ready() {}
                if let Some(result) = self.readchannel.read_value() {
                    // making sure result is the correct type
                    if let ElevatorActuatorInterfaceResultArgs::Raise(_) = *result {
                        self.readchannel.reset();
                        (*result).clone()
                    } else {
                        eprint!("reading wrong result type");
                        self.readchannel.reset();
                        ElevatorActuatorInterfaceResultArgs::None
                    }
                } else {
                    eprint!("reading empty result type");
                    self.readchannel.reset();
                    ElevatorActuatorInterfaceResultArgs::None
                }
            }
            _ => {
                eprint!("dispatch encounters None argument!");
                self.readchannel.reset();
                ElevatorActuatorInterfaceResultArgs::None
            }
        }
    }
}

// stub implementations
impl BasicStub for FlightController {}
impl ElevatorActuatorInterfaceStub for FlightController {
    fn get_angle(&self) -> f32 {
        // Track this command for display
        FC_LAST_COMMAND.store(3, Ordering::SeqCst);
        FC_LAST_DEGREE.store(0f32.to_bits(), Ordering::SeqCst);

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
        FC_LAST_COMMAND.store(1, Ordering::SeqCst);
        FC_LAST_DEGREE.store(degree.to_bits(), Ordering::SeqCst);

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
        FC_LAST_COMMAND.store(2, Ordering::SeqCst);
        FC_LAST_DEGREE.store(degree.to_bits(), Ordering::SeqCst);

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

impl ActiveComponent for FlightController {
    fn run(&mut self) -> Result<(), u8> {
        eprintln!("FlightController running!");
        self.update();
        Ok(())
    }
}

impl FlightController {
    pub fn initialize(context: FlightControllerContext) -> Self {
        FlightController {
            fd_if: FlightDisplayInterface {
                message_buf: context.message_buf.writer(),
            },
            sensor: AirDataSensorInterfaceStub {
                alt_buf_reader: context.alt_buf.reader(),
                air_buf_reader: context.air_buf.reader(),
            },
            actuator: context.actuator,
        }
    }

    /*
     * Flight control constants
     */
    const TARGET_ALTITUDE: f32 = 10000.0; // Target cruising altitude in feet
    const TARGET_AIRSPEED: f32 = 250.0; // Target airspeed in knots
    const ALTITUDE_GAIN: f32 = 0.001; // How much angle per foot of altitude error
    const AIRSPEED_GAIN: f32 = 0.01; // How much angle per knot of airspeed error
    const MAX_ANGLE: f32 = 30.0; // Maximum elevator angle

    fn update(&mut self) {
        // Fetch altitude and speed from datasensor
        let mut current_speed: Option<f32> = None;
        let mut current_altitude: Option<f32> = None;

        if let Some(altitude) = self.sensor.alt_buf_reader.read_value() {
            current_altitude = Some(*altitude);
        }
        if let Some(airspeed) = self.sensor.air_buf_reader.read_value() {
            current_speed = Some(*airspeed);
        }

        // Get current elevator angle
        let current_angle = self.get_angle();

        // Calculate desired angle based on altitude and airspeed errors
        let altitude_error = current_altitude.unwrap_or(0.0) - Self::TARGET_ALTITUDE;
        let airspeed_error = current_speed.unwrap_or(0.0) - Self::TARGET_AIRSPEED;

        // If below target altitude, pitch up (positive angle)
        // If above target altitude, pitch down (negative angle)
        // If too slow, pitch down to gain speed
        // If too fast, pitch up to slow down
        let desired_angle =
            -altitude_error * Self::ALTITUDE_GAIN - airspeed_error * Self::AIRSPEED_GAIN;

        // Clamp to max angle
        let desired_angle = desired_angle.clamp(-Self::MAX_ANGLE, Self::MAX_ANGLE);

        // Calculate adjustment needed
        let angle_adjustment = desired_angle - current_angle;

        // Always send display update (no rate limiting)
        self.send(current_speed, current_altitude, current_angle);

        // Apply adjustment
        if angle_adjustment > 0.0 {
            let _ = self.raise(angle_adjustment.min(2.0)); // Limit rate of change
        } else if angle_adjustment < 0.0 {
            let _ = self.lower((-angle_adjustment).min(2.0));
        }
    }

    /** sending the data to display */
    fn send(&self, current_speed: Option<f32>, current_alt: Option<f32>, current_angle: f32) {
        let speed_str = match current_speed {
            Some(s) => format!("{:>7.1}", s),
            None => format!("{:>7}", "unknown"),
        };
        let alt_str = match current_alt {
            Some(a) => format!("{:>7.1}", a),
            None => format!("{:>7}", "unknown"),
        };
        let angle_str = format!("{:>5.1}", current_angle);

        // Labels: Velocity (airspeed), Altitude, Angle (elevator angle)
        let message = format!(
            "Velocity:{} Altitude:{} Angle:{}",
            speed_str, alt_str, angle_str
        );

        // Send the message to messagebuf
        self.fd_if
            .message_buf
            .write_value_overwrite(string_to_fixed_array(&message));
    }
}
