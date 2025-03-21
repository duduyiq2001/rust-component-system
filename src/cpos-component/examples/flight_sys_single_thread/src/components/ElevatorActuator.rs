use component_core::libs::component::{
    ActiveComponent::ActiveComponent, BasicComponent::BasicComponent,
};
use component_core::libs::connector::DataPort::{DataPortReader, DataPortWriter};
use component_core::libs::connector::ProcedureCall::{CallArgs, ClientHandlerTrait, ReturnArgs};
use component_core::libs::connector::ProcedureCall::{
    ClientHandler, ClientListenerTrait, StubManager,
};
use component_core::libs::context::Context::Context;
use component_core::libs::faucet::{BasicFaucet::BasicFaucet, BasicStub::BasicStub};
use component_core::utilities::io::BasicComponentReadWrite::{ComponentReader, ComponentWriter};
//attribute struct
pub struct ElevatorActuator {
    angle: f32,
    actuator_if:
        ClientHandler<ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs>,
}

// context generated for the airsensor
pub struct ElevatorActuatorContext {
    pub angle: f32,
    pub actuator_if:
        ClientHandler<ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs>,
}
//faucet interfaces
trait ElevatorActuatorInterface: BasicFaucet {
    fn get_angle(&self) -> f32;
    fn raise(&mut self, degree: f32) -> Result<(), u8>;
    fn lower(&mut self, degree: f32) -> Result<(), u8>;
}
// faucet interface param types
#[derive(Clone, Default)]
pub enum ElevatorActuatorInterfaceCallArgs {
    GetAngle {},
    Raise {
        degree: f32,
    },
    Lower {
        degree: f32,
    },
    #[default]
    None,
}
impl CallArgs for ElevatorActuatorInterfaceCallArgs {}
#[derive(Clone, Default)]
pub enum ElevatorActuatorInterfaceResultArgs {
    GetAngle(f32),
    Raise(Result<(), u8>),
    Lower(Result<(), u8>),
    #[default]
    None,
}
impl ReturnArgs for ElevatorActuatorInterfaceResultArgs {}
//stubs

//trait implementations

impl Context for ElevatorActuatorContext {}

impl BasicFaucet for ElevatorActuator {}

impl ElevatorActuatorInterface for ElevatorActuator {
    fn get_angle(&self) -> f32 {
        // need implemenation
        self.angle
    }
    fn raise(&mut self, degree: f32) -> Result<(), u8> {
        self.angle += degree;
        eprintln!("angle being adjusted");
        Ok(())
    }
    fn lower(&mut self, degree: f32) -> Result<(), u8> {
        self.angle += degree;
        eprintln!("angle being adjusted");
        Ok(())
    }
}

impl
    ClientHandlerTrait<
        ElevatorActuatorInterfaceCallArgs,
        ElevatorActuatorInterfaceResultArgs,
        ElevatorActuator,
    > for ClientHandler<ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs>
{
    fn handle(&mut self, reader: usize, writer: usize, parent: &mut ElevatorActuator) {
        // match on reader

        let readerport = &self.readchannels[reader];
        let writerport = &self.writechannels[writer];
        match readerport.read_value() {
            Some(guard) => {
                // moves the value
                match *guard {
                    ElevatorActuatorInterfaceCallArgs::GetAngle {} => {
                        // call method
                        writerport.write_value(ElevatorActuatorInterfaceResultArgs::GetAngle(
                            parent.get_angle(),
                        ));
                    }
                    ElevatorActuatorInterfaceCallArgs::Lower { degree } => {
                        writerport.write_value(ElevatorActuatorInterfaceResultArgs::Lower(
                            parent.lower(degree),
                        ));
                    }
                    ElevatorActuatorInterfaceCallArgs::Raise { degree } => {
                        writerport.write_value(ElevatorActuatorInterfaceResultArgs::Raise(
                            parent.raise(degree),
                        ));
                    }
                    ElevatorActuatorInterfaceCallArgs::None => {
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
        // call according functions
        // write back
    }
}

impl BasicComponent for ElevatorActuator {}
impl ActiveComponent for ElevatorActuator {
    // curstom implementation
    fn run(&mut self) -> Result<(), u8> {
        eprintln!("Actuator running!");

        // // handle requests
        // Move (take) the client handler out of self.
        let mut handler = std::mem::take(&mut self.actuator_if);
        // Now there is no borrow conflict because self.actuator_if has been moved.
        handler.listen(
            <ClientHandler<
                ElevatorActuatorInterfaceCallArgs,
                ElevatorActuatorInterfaceResultArgs
            > as ClientHandlerTrait<
                ElevatorActuatorInterfaceCallArgs,
                ElevatorActuatorInterfaceResultArgs,
                ElevatorActuator
            >>::handle,
            self // pass self as the mutable parent.
        );
        self.actuator_if = handler;
        Ok(())
    }
}

impl ElevatorActuator {
    pub fn initialize(context: ElevatorActuatorContext) -> Self {
        let inst = ElevatorActuator {
            angle: context.angle,
            actuator_if: context.actuator_if,
        };

        inst
    }
}
// leader follower
// each thread has its own partition of dataport
// queuing requests
