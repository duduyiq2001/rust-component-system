use super::ElevatorActuator::ElevatorActuatorContext;
use crate::components::ElevatorActuator::{
    ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs,
};
use crate::helpers::conversion::string_to_fixed_array;
use crate::helpers::utilities::current_time;
use component_core::libs::component::{
    ActiveComponent::ActiveComponent, BasicComponent::BasicComponent,
};
use component_core::libs::connector::DataPort::{DataPort, DataPortReader, DataPortWriter};
use component_core::libs::connector::ProcedureCall::{CallArgs, ReturnArgs};
use component_core::libs::connector::ProcedureCall::{
    ClientHandler, ClientHandlerTrait, ClientListenerTrait, StubManager, StubManagerTrait,
};
use component_core::libs::context::Context::Context;
use component_core::libs::faucet::{BasicFaucet::BasicFaucet, BasicStub::BasicStub};
use component_core::utilities::io::BasicComponentReadWrite::ComponentReader;
use component_core::utilities::io::BasicComponentReadWrite::ComponentWriter;

// attribute struct

pub struct FlightController {
    rate: u8,
    if_display: bool,
    fc_if: ClientHandler<FlightControllerInterfaceCallArgs, FlightControllerInterfaceResultArgs>,
    fd_if: FlightDisplayInterface,
    sensor: AirDataSensorInterfaceStub,
    actuator: StubManager<ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs>,
}
pub struct FlightControllerContext<'a> {
    pub rate: u8,
    pub if_display: bool,
    pub fc_if:
        ClientHandler<FlightControllerInterfaceCallArgs, FlightControllerInterfaceResultArgs>,
    pub message_buf: &'a DataPort<[char; 30]>,
    pub alt_buf: &'a DataPort<f32>,
    pub air_buf: &'a DataPort<f32>,
    pub actuator:
        StubManager<ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs>,
}

// faucet interfaces
trait FlightControllerInterface: BasicFaucet {
    fn get_rate(&self) -> u8;
    fn set_rate(&mut self, rate: u8) -> Result<(), u8>;
    // bool if_display();
    fn set_if_display(&mut self, flag: bool) -> Result<(), u8>;
}
// faucet interface param types
#[derive(Clone, Default)]
pub enum FlightControllerInterfaceCallArgs {
    GetRate {},
    SetRate {
        rate: u8,
    },
    SetIfDisplay {
        flag: bool,
    },
    #[default]
    None,
}

impl CallArgs for FlightControllerInterfaceCallArgs {}
#[derive(Clone, Default)]
pub enum FlightControllerInterfaceResultArgs {
    GetRate(u8),
    SetRate(Result<(), u8>),
    SetIfDisplay(Result<(), u8>),
    #[default]
    None,
}

impl ReturnArgs for FlightControllerInterfaceResultArgs {}
pub struct FlightDisplayInterface {
    message_buf: DataPortWriter<[char; 30]>,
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

impl BasicComponent for FlightController {}

// Faucet implementations
impl BasicFaucet for FlightController {}
impl FlightControllerInterface for FlightController {
    fn get_rate(&self) -> u8 {
        self.rate
    }
    fn set_rate(&mut self, rate: u8) -> Result<(), u8> {
        self.rate = rate;
        Ok(())
    }
    // bool if_display();
    fn set_if_display(&mut self, flag: bool) -> Result<(), u8> {
        self.if_display = flag;
        Ok(())
    }
}

impl
    ClientHandlerTrait<
        FlightControllerInterfaceCallArgs,
        FlightControllerInterfaceResultArgs,
        FlightController,
    > for ClientHandler<FlightControllerInterfaceCallArgs, FlightControllerInterfaceResultArgs>
{
    fn handle(&mut self, reader: usize, writer: usize, parent: &mut FlightController) {
        // match on reader

        let readerport = &self.readchannels[reader];
        let writerport = &self.writechannels[writer];
        match readerport.read_value() {
            Some(guard) => {
                // moves the value
                match *guard {
                    FlightControllerInterfaceCallArgs::GetRate {} => {
                        // call method
                        writerport.write_value(FlightControllerInterfaceResultArgs::GetRate(
                            parent.get_rate(),
                        ));
                    }
                    FlightControllerInterfaceCallArgs::SetRate { rate } => {
                        writerport.write_value(FlightControllerInterfaceResultArgs::SetRate(
                            parent.set_rate(rate),
                        ));
                    }
                    FlightControllerInterfaceCallArgs::SetIfDisplay { flag } => {
                        writerport.write_value(FlightControllerInterfaceResultArgs::SetIfDisplay(
                            parent.set_if_display(flag),
                        ));
                    }
                    FlightControllerInterfaceCallArgs::None => {
                        eprintln!("None is called on dataport!")
                    }
                }
            }
            None => {
                eprintln!("reading empty port actuator if!")
            }
        };
        //clear
        readerport.reset();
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
                // we disable blocked waiting for single thread context
                // while !self.readchannel.is_ready() {}
                if let Some(result) = self.readchannel.read_value() {
                    // making sure result is the correct type
                    if let ElevatorActuatorInterfaceResultArgs::GetAngle(_) = *result {
                        /**
                         * Very important!!!!
                         */
                        self.readchannel.reset();
                        return (*result).clone();
                    } else {
                        self.readchannel.reset();
                        eprintln!("reading wrong result type");
                        return ElevatorActuatorInterfaceResultArgs::None;
                    }
                    //clear
                    self.readchannel.reset();
                } else {
                    self.readchannel.reset();
                    // for single thread we can just return a default value
                    eprintln!("reading empty result type");
                    return ElevatorActuatorInterfaceResultArgs::None;
                }
            }
            ElevatorActuatorInterfaceCallArgs::Lower { degree } => {
                // write to port
                self.writechannel.write_value(call_args);
                // wait for results
                eprintln!("waiting for response from elevatoractuator");
                // while !self.readchannel.is_ready() {}
                if let Some(result) = self.readchannel.read_value() {
                    // making sure result is the correct type
                    if let ElevatorActuatorInterfaceResultArgs::Lower(_) = *result {
                        self.readchannel.reset();
                        return (*result).clone();
                    } else {
                        self.readchannel.reset();
                        eprintln!("reading wrong result type");
                        return ElevatorActuatorInterfaceResultArgs::None;
                    }
                    //clear
                    self.readchannel.reset();
                } else {
                    self.readchannel.reset();
                    eprintln!("reading empty result type");
                    return ElevatorActuatorInterfaceResultArgs::None;
                }
            }
            ElevatorActuatorInterfaceCallArgs::Raise { degree } => {
                // write to port
                self.writechannel.write_value(call_args);
                // wait for results
                eprintln!("waiting for response from elevatoractuator");
                // while !self.readchannel.is_ready() {}
                if let Some(result) = self.readchannel.read_value() {
                    // making sure result is the correct type
                    if let ElevatorActuatorInterfaceResultArgs::Raise(_) = *result {
                        self.readchannel.reset();
                        return (*result).clone();
                    } else {
                        self.readchannel.reset();
                        eprintln!("reading wrong result type");
                        return ElevatorActuatorInterfaceResultArgs::None;
                    }
                    //clear
                    self.readchannel.reset();
                } else {
                    self.readchannel.reset();
                    eprintln!("reading empty result type");
                    return ElevatorActuatorInterfaceResultArgs::None;
                }
            }
            _ => {
                eprintln!("dispatch encounters None argument!");
                return ElevatorActuatorInterfaceResultArgs::None;
            }
        }
    }
}

// stub implementations
impl BasicStub for FlightController {}
impl ElevatorActuatorInterfaceStub for FlightController {
    fn get_angle(&self) -> f32 {
        if let ElevatorActuatorInterfaceResultArgs::GetAngle(result) = self
            .actuator
            .dispatch(ElevatorActuatorInterfaceCallArgs::GetAngle {})
        {
            result
        } else {
            -1.0
        }
    }
    fn raise(&self, degree: f32) -> Result<(), u8> {
        if let ElevatorActuatorInterfaceResultArgs::Raise(result) = self
            .actuator
            .dispatch(ElevatorActuatorInterfaceCallArgs::Raise { degree: degree })
        {
            result
        } else {
            Err(1)
        }
    }
    fn lower(&self, degree: f32) -> Result<(), u8> {
        if let ElevatorActuatorInterfaceResultArgs::Lower(result) = self
            .actuator
            .dispatch(ElevatorActuatorInterfaceCallArgs::Lower { degree: degree })
        {
            result
        } else {
            Err(1)
        }
    }
}
impl ActiveComponent for FlightController {
    fn run(&mut self) -> Result<(), u8> {
        eprint!("FlightController running!");
        // application implemenatations
        // // handle requests
        // Move (take) the client handler out of self.
        let mut handler: ClientHandler<
            FlightControllerInterfaceCallArgs,
            FlightControllerInterfaceResultArgs,
        > = std::mem::take(&mut self.fc_if);
        // Now there is no borrow conflict because self.actuator_if has been moved.
        handler.listen(
            <ClientHandler<
                FlightControllerInterfaceCallArgs,
                FlightControllerInterfaceResultArgs
            > as ClientHandlerTrait<
                FlightControllerInterfaceCallArgs,
                FlightControllerInterfaceResultArgs,
                FlightController
            >>::handle,
            self // pass self as the mutable parent.
        );
        self.update();
        // putting the handler back

        self.fc_if = handler;

        Ok(())
    }
}
impl FlightController {
    pub fn initialize(context: FlightControllerContext) -> Self {
        FlightController {
            rate: context.rate,
            if_display: context.if_display,
            fc_if: context.fc_if,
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

    /**
     ** user custom helper functions
     */
    const ADJUST_RATE: f32 = 0.1;
    const UNIT_INTERVAL: u8 = 30;
    fn update(&mut self) {
        // fetch altitude and speed from datasensor
        let mut ideal_angle: f32 = 0.0;
        let mut current_speed: Option<f32> = None;
        let mut current_altitude: Option<f32> = None;
        if let Some(altitude) = self.sensor.alt_buf_reader.read_value() {
            current_altitude = Some(*altitude);
            if let Some(airspeed) = self.sensor.air_buf_reader.read_value() {
                current_speed = Some(*airspeed);
                ideal_angle += *altitude + *airspeed;
                // fetch current angle
            } else {
                ideal_angle += *altitude;
            }
        }
        let current_time = current_time();
        if self.if_display && (current_time % self.rate as u64) == 0 {
            // get adjusted rate
            // let adjusted_angle = (ideal_angle - current_angle) * Self::ADJUST_RATE;
            let adjusted_angle: f32 = 1.0;
            // update angle // in single thread this method always get blocked
            eprintln!("raise called");
            self.raise(adjusted_angle);
        } else {
            // get current angle
            let current_angle = self.get_angle();
            eprintln!("send called");
            /**
             * sending the current information to the manual controller,
             * determined by rate and the flag
             */
            // get current time
            if (current_angle >= 0.0) {
                self.send(current_speed, current_altitude, current_angle);
            }
        }
    }

    /** sending the data to client */
    fn send(&self, current_speed: Option<f32>, current_alt: Option<f32>, current_angle: f32) {
        // We reserve exactly 7 characters for speed and altitude,
        // and 5 for the angle. For a Copy type (like f32), we format with one decimal.
        // If the value is not available, we print "unknown" (which we right-align into 7 characters).
        let speed_str = match current_speed {
            Some(s) => format!("{:>7.1}", s),
            None => format!("{:>7}", "unknown"),
        };
        let alt_str = match current_alt {
            Some(a) => format!("{:>7.1}", a),
            None => format!("{:>7}", "unknown"),
        };
        let angle_str = format!("{:>5.1}", current_angle);

        // Now we build a message with labels. The fixed parts ("V:", " A:", " R:") add up to 2 + 3 + 3 = 8 characters.
        // Total length = 8 + 7 + 7 + 5 = 27 characters, which is under 30.
        let message = format!("V:{} A:{} R:{}", speed_str, alt_str, angle_str);

        // Send the message to messagebuf
        self.fd_if
            .message_buf
            .write_value_overwrite(string_to_fixed_array(&message));
    }
}
