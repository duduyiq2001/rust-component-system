use component_core::libs::component::{
    ActiveComponent::ActiveComponent,
    BasicComponent::BasicComponent,
};
use component_core::libs::context::Context::Context;
use component_core::libs::connector::ProcedureCall::{ StubManager, ClientHandler };
use component_core::libs::faucet::{ BasicFaucet::BasicFaucet, BasicStub::BasicStub };
use component_core::libs::connector::ProcedureCall::{ CallArgs, ReturnArgs };
//attribute struct
pub struct ElevatorActuator {
    angle: f32,
    actuator_if: ClientHandler<
        ElevatorActuatorInterfaceCallArgs,
        ElevatorActuatorInterfaceResultArgs
    >,
}

// context generated for the airsensor
pub struct ElevatorActuatorContext {
    pub angle: f32,
    pub actuator_if: ClientHandler<
        ElevatorActuatorInterfaceCallArgs,
        ElevatorActuatorInterfaceResultArgs
    >,
}
//faucet interfaces
trait ElevatorActuatorInterface: BasicFaucet {
    fn get_angle() -> f32;
    fn raise(degree: f32) -> Result<(), u8>;
    fn lower(degree: f32) -> Result<(), u8>;
}
// faucet interface param types
pub enum ElevatorActuatorInterfaceCallArgs {
    GetAngle {},
    Raise {
        degree: f32,
    },
    Lower {
        degree: f32,
    },
    None,
}
impl CallArgs for ElevatorActuatorInterfaceCallArgs {}

pub enum ElevatorActuatorInterfaceResultArgs {
    GetAngle(),
    Raise(Result<(), u8>),
    Lower(Result<(), u8>),
    None,
}
impl ReturnArgs for ElevatorActuatorInterfaceResultArgs {}
//stubs

//trait implementations

impl Context for ElevatorActuatorContext {}

impl BasicComponent for ElevatorActuator {}
impl ActiveComponent for ElevatorActuator {
    // curstom implementation
    fn run(&mut self) -> Result<(), u8> {
        print!("Actuator running!");
        Ok(())
    }
}

impl ElevatorActuator {
    pub fn initialize(context: ElevatorActuatorContext) -> Self {
        ElevatorActuator {
            angle: context.angle,
            actuator_if: context.actuator_if,
        }
    }
}
