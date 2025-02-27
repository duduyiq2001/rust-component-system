use component_core::libs::component::{
    ActiveComponent::ActiveComponent,
    BasicComponent::BasicComponent,
};
use component_core::libs::context::Context::Context;
use component_core::libs::connector::ProcedureCall::{ StubManager, ClientHandler };
use component_core::libs::connector::DataPort::{ DataPort, DataPortWriter, DataPortReader };
use component_core::libs::faucet::{ BasicFaucet::BasicFaucet, BasicStub::BasicStub };
use crate::components::ElevatorActuator::{
    ElevatorActuatorInterfaceCallArgs,
    ElevatorActuatorInterfaceResultArgs,
};
use component_core::libs::connector::ProcedureCall::{ CallArgs, ReturnArgs };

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
    fn get_rate(outer: &FlightController) -> u8;
    fn set_rate(outer: &mut FlightController, rate: u8) -> Result<(), u8>;
    // bool if_display();
    fn set_if_display(flag: bool) -> Result<(), u8>;
}
// faucet interface param types
pub enum FlightControllerInterfaceCallArgs {
    GetRate {},
    SetRate {
        rate: u8,
    },
    SetIfDisplay {
        flag: bool,
    },
    None,
}

impl CallArgs for FlightControllerInterfaceCallArgs {}

pub enum FlightControllerInterfaceResultArgs {
    GetRate(u8),
    SetRate(Result<(), u8>),
    SetIfDisplay(Result<(), u8>),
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

trait ElevatorActuatorInterfaceStub: BasicStub {
    fn get_angle() -> f32;
    fn raise(degree: f32) -> Result<(), u8>;
    fn lower(degree: f32) -> Result<(), u8>;
}
// trait implementations
// Trait implementations
impl<'a> Context for FlightControllerContext<'a> {}

impl BasicComponent for FlightController {}

impl ActiveComponent for FlightController {
    fn run(&mut self) -> Result<(), u8> {
        println!("FlightController running!");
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
}
