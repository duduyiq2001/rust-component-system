use component_core::libs::component::{
    ActiveComponent::ActiveComponent,
    BasicComponent::BasicComponent,
};
use component_core::libs::context::Context::Context;
use component_core::libs::connector::ProcedureCall::{
    ClientHandler,
    ClientHandlerTrait,
    StubManager,
    StubManagerTrait,
};
use component_core::libs::connector::DataPort::{ DataPort, DataPortWriter, DataPortReader };
use component_core::libs::faucet::{ BasicFaucet::BasicFaucet, BasicStub::BasicStub };
use crate::components::ElevatorActuator::{
    ElevatorActuatorInterfaceCallArgs,
    ElevatorActuatorInterfaceResultArgs,
};
use component_core::libs::connector::ProcedureCall::{ CallArgs, ReturnArgs };
use component_core::utilities::io::BasicComponentReadWrite::ComponentReader;
use component_core::utilities::io::BasicComponentReadWrite::ComponentWriter;
use super::ElevatorActuator::ElevatorActuatorContext;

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
    pub fc_if: ClientHandler<
        FlightControllerInterfaceCallArgs,
        FlightControllerInterfaceResultArgs
    >,
    pub message_buf: &'a DataPort<[char; 30]>,
    pub alt_buf: &'a DataPort<f32>,
    pub air_buf: &'a DataPort<f32>,
    pub actuator: StubManager<
        ElevatorActuatorInterfaceCallArgs,
        ElevatorActuatorInterfaceResultArgs
    >,
}

// faucet interfaces
trait FlightControllerInterface: BasicFaucet {
    fn get_rate(&self) -> u8;
    fn set_rate(&mut self, rate: u8) -> Result<(), u8>;
    // bool if_display();
    fn set_if_display(&self, flag: bool) -> Result<(), u8>;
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

impl ActiveComponent for FlightController {
    fn run(&mut self) -> Result<(), u8> {
        println!("FlightController running!");
        // application implemenatations
        // // handle requests
        // Move (take) the client handler out of self.
        let mut handler = std::mem::take(&mut self.fc_if);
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

        Ok(())
    }
}
// Faucet implementations
impl BasicFaucet for FlightController {}
impl FlightControllerInterface for FlightController {
    fn get_rate(&self) -> u8 {
        0
    }
    fn set_rate(&mut self, rate: u8) -> Result<(), u8> {
        Ok(())
    }
    // bool if_display();
    fn set_if_display(&self, flag: bool) -> Result<(), u8> {
        Ok(())
    }
}

impl ClientHandlerTrait<
    FlightControllerInterfaceCallArgs,
    FlightControllerInterfaceResultArgs,
    FlightController
>
for ClientHandler<FlightControllerInterfaceCallArgs, FlightControllerInterfaceResultArgs> {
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
                        writerport.write_value(
                            FlightControllerInterfaceResultArgs::GetRate(parent.get_rate())
                        );
                    }
                    FlightControllerInterfaceCallArgs::SetRate { rate } => {
                        writerport.write_value(
                            FlightControllerInterfaceResultArgs::SetRate(parent.set_rate(rate))
                        );
                    }
                    FlightControllerInterfaceCallArgs::SetIfDisplay { flag } => {
                        writerport.write_value(
                            FlightControllerInterfaceResultArgs::SetIfDisplay(
                                parent.set_if_display(flag)
                            )
                        );
                    }
                    FlightControllerInterfaceCallArgs::None => {
                        print!("None is called on dataport!")
                    }
                }
            }
            None => { print!("reading empty port actuator if!") }
        };
    }
}

impl StubManagerTrait<ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs>
for StubManager<ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs> {
    fn dispatch(
        &self,
        call_args: ElevatorActuatorInterfaceCallArgs
    ) -> ElevatorActuatorInterfaceResultArgs {
        match call_args {
            ElevatorActuatorInterfaceCallArgs::GetAngle {} => {
                // write to port
                self.writechannel.write_value(call_args);
                // wait for results
                print!("waiting for response from elevatoractuator");
                while !self.readchannel.is_ready() {}
                if let Some(result) = self.readchannel.read_value() {
                    // making sure result is the correct type
                    if let ElevatorActuatorInterfaceResultArgs::GetAngle(_) = *result {
                        /**
                         * Very important!!!!
                         */
                        self.readchannel.reset();
                        (*result).clone()
                    } else {
                        eprint!("reading wrong result type");
                        ElevatorActuatorInterfaceResultArgs::None
                    }
                } else {
                    eprint!("reading empty result type");
                    ElevatorActuatorInterfaceResultArgs::None
                }
            }
            ElevatorActuatorInterfaceCallArgs::Lower { degree } => {
                // write to port
                self.writechannel.write_value(call_args);
                // wait for results
                print!("waiting for response from elevatoractuator");
                while !self.readchannel.is_ready() {}
                if let Some(result) = self.readchannel.read_value() {
                    // making sure result is the correct type
                    if let ElevatorActuatorInterfaceResultArgs::Lower(_) = *result {
                        (*result).clone()
                    } else {
                        eprint!("reading wrong result type");
                        ElevatorActuatorInterfaceResultArgs::None
                    }
                } else {
                    eprint!("reading empty result type");
                    ElevatorActuatorInterfaceResultArgs::None
                }
            }
            ElevatorActuatorInterfaceCallArgs::Raise { degree } => {
                // write to port
                self.writechannel.write_value(call_args);
                // wait for results
                print!("waiting for response from elevatoractuator");
                while !self.readchannel.is_ready() {}
                if let Some(result) = self.readchannel.read_value() {
                    // making sure result is the correct type
                    if let ElevatorActuatorInterfaceResultArgs::Raise(_) = *result {
                        (*result).clone()
                    } else {
                        eprint!("reading wrong result type");
                        ElevatorActuatorInterfaceResultArgs::None
                    }
                } else {
                    eprint!("reading empty result type");
                    ElevatorActuatorInterfaceResultArgs::None
                }
            }
            _ => {
                eprint!("dispatch encounters None argument!");
                ElevatorActuatorInterfaceResultArgs::None
            }
        }
    }
}

// stub implementations
impl BasicStub for FlightController {}
impl ElevatorActuatorInterfaceStub for FlightController {
    fn get_angle(&self) -> f32 {
        if
            let ElevatorActuatorInterfaceResultArgs::GetAngle(result) = self.actuator.dispatch(
                ElevatorActuatorInterfaceCallArgs::GetAngle {}
            )
        {
            result
        } else {
            0.0
        }
    }
    fn raise(&self, degree: f32) -> Result<(), u8> {
        if
            let ElevatorActuatorInterfaceResultArgs::Raise(result) = self.actuator.dispatch(
                ElevatorActuatorInterfaceCallArgs::Raise { degree: degree }
            )
        {
            result
        } else {
            Err(1)
        }
    }
    fn lower(&self, degree: f32) -> Result<(), u8> {
        if
            let ElevatorActuatorInterfaceResultArgs::Lower(result) = self.actuator.dispatch(
                ElevatorActuatorInterfaceCallArgs::Lower { degree: degree }
            )
        {
            result
        } else {
            Err(1)
        }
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
    fn update(&mut self) {
        // fetch angle and speed from datasensor

    }

    fn send(&self) {
        value(self.altitute);
    }
}
