use component_core::libs::component::{
    ActiveComponent::ActiveComponent, BasicComponent::BasicComponent,
};
use component_core::libs::connector::ProcedureCall::{
    CallArgs, ClientHandler, ClientHandlerTrait, ClientListenerTrait, ReturnArgs,
};
use component_core::libs::context::Context::Context;
use component_core::libs::faucet::BasicFaucet::BasicFaucet;
use component_core::utilities::io::BasicComponentReadWrite::{ComponentReader, ComponentWriter};

pub struct ElevatorActuator {
    angle: f32,
    pub actuator_if:
        ClientHandler<ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs>,
}

pub struct ElevatorActuatorContext {
    pub angle: f32,
    pub actuator_if:
        ClientHandler<ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs>,
}

impl Context for ElevatorActuatorContext {}

// Interface definition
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

// Stub trait for clients
pub trait ElevatorActuatorInterfaceStub {
    fn get_angle(&self) -> f32;
    fn raise(&self, degree: f32) -> Result<(), u8>;
    fn lower(&self, degree: f32) -> Result<(), u8>;
}

impl BasicComponent for ElevatorActuator {
    fn get_component_name(&self) -> String {
        "ElevatorActuator".to_string()
    }
}

impl BasicFaucet for ElevatorActuator {}

// Faucet interface implementation
trait ElevatorActuatorInterface: BasicFaucet {
    fn get_angle(&self) -> f32;
    fn raise(&mut self, degree: f32) -> Result<(), u8>;
    fn lower(&mut self, degree: f32) -> Result<(), u8>;
}

impl ElevatorActuatorInterface for ElevatorActuator {
    fn get_angle(&self) -> f32 {
        self.angle
    }

    fn raise(&mut self, degree: f32) -> Result<(), u8> {
        self.angle += degree;
        if self.angle > 45.0 {
            self.angle = 45.0;
        }
        Ok(())
    }

    fn lower(&mut self, degree: f32) -> Result<(), u8> {
        self.angle -= degree;
        if self.angle < -45.0 {
            self.angle = -45.0;
        }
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
    fn handle(&self, reader: usize, writer: usize, parent: &mut ElevatorActuator) {
        let readerport = &self.readchannels[reader];
        let writerport = &self.writechannels[writer];
        match readerport.read_value() {
            Some(guard) => match *guard {
                ElevatorActuatorInterfaceCallArgs::GetAngle {} => {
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
                ElevatorActuatorInterfaceCallArgs::None => {}
            },
            None => {}
        };
        readerport.reset();
    }
}

impl ElevatorActuator {
    pub fn initialize(context: ElevatorActuatorContext) -> Self {
        ElevatorActuator {
            angle: context.angle,
            actuator_if: context.actuator_if,
        }
    }

    pub fn get_current_angle(&self) -> f32 {
        self.angle
    }
}

impl ActiveComponent for ElevatorActuator {
    fn run(&mut self) -> Result<(), u8> {
        // Move handler out of self to avoid borrow conflict
        let mut handler = std::mem::take(&mut self.actuator_if);
        handler.listen(
            <ClientHandler<
                ElevatorActuatorInterfaceCallArgs,
                ElevatorActuatorInterfaceResultArgs,
            > as ClientHandlerTrait<
                ElevatorActuatorInterfaceCallArgs,
                ElevatorActuatorInterfaceResultArgs,
                ElevatorActuator,
            >>::handle,
            self,
        );
        self.actuator_if = handler;
        Ok(())
    }
}
