use std::io::BufWriter;
use component_core::libs::component::{
    ActiveComponent::ActiveComponent,
    BasicComponent::BasicComponent,
};
use std::fs::File;
use component_core::libs::context::Context::Context;
use component_core::libs::connector::ProcedureCall::{ StubManager, ClientHandler };
use component_core::libs::connector::DataPort::{ DataPort, DataPortReader };
use component_core::libs::faucet::{ BasicFaucet::BasicFaucet, BasicStub::BasicStub };
use crate::components::ElevatorActuator::{
    ElevatorActuatorInterfaceCallArgs,
    ElevatorActuatorInterfaceResultArgs,
};
use crate::components::FlightController::{
    FlightControllerInterfaceCallArgs,
    FlightControllerInterfaceResultArgs,
};
pub struct ManualControls {
    outstream: BufWriter<File>,
    actuator: StubManager<ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs>,
    display: FlightDisplayInterfaceStub,
    control: StubManager<FlightControllerInterfaceCallArgs, FlightControllerInterfaceResultArgs>,
}
// stubs
trait ElevatorActuatorInterfaceStub: BasicStub {
    fn get_angle() -> f32;
    fn raise(degree: f32) -> Result<(), u8>;
    fn lower(degree: f32) -> Result<(), u8>;
}

pub struct FlightDisplayInterfaceStub {
    message_buf_reader: DataPortReader<[char; 30]>,
}

trait FlightControllerInterfaceStub {
    fn get_rate(&self) -> u8;
    fn set_rate(&mut self, rate: u8) -> Result<(), u8>;
    // bool if_display();
    fn set_if_display(flag: bool) -> Result<(), u8>;
}
// context generated for the airsensor
pub struct ManualControlsContext<'a> {
    pub filename: String,
    pub actuator: StubManager<
        ElevatorActuatorInterfaceCallArgs,
        ElevatorActuatorInterfaceResultArgs
    >,
    pub message_buf: &'a DataPort<[char; 30]>,
    pub control: StubManager<
        FlightControllerInterfaceCallArgs,
        FlightControllerInterfaceResultArgs
    >,
}

// trait implementation
impl<'a> Context for ManualControlsContext<'a> {}

impl BasicComponent for ManualControls {}
impl ActiveComponent for ManualControls {
    // curstom implementation
    fn run(&mut self) -> Result<(), u8> {
        print!("Manual Control running!");
        Ok(())
    }
}

impl ManualControls {
    pub fn initialize(context: ManualControlsContext) -> Self {
        ManualControls {
            outstream: BufWriter::new(File::open(context.filename).expect("Failed to open file")),
            actuator: context.actuator,
            display: FlightDisplayInterfaceStub {
                message_buf_reader: context.message_buf.reader(),
            },
            control: context.control,
        }
    }
}
