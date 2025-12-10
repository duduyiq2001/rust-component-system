use crate::components::ElevatorActuator::{
    ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs,
};
use crate::components::FlightController::{
    ElevatorActuatorInterfaceStub, FlightControllerInterfaceCallArgs,
    FlightControllerInterfaceResultArgs,
};
use component_core::libs::component::{
    ActiveComponent::ActiveComponent, BasicComponent::BasicComponent,
};
use component_core::libs::connector::DataPort::{DataPort, DataPortReader};
use component_core::libs::connector::ProcedureCall::{
    ClientHandler, StubManager, StubManagerTrait,
};
use component_core::libs::context::Context::Context;
use component_core::libs::faucet::{BasicFaucet::BasicFaucet, BasicStub::BasicStub};
use component_core::utilities::io::BasicComponentReadWrite::ComponentReader;
use component_core::utilities::io::BasicComponentReadWrite::ComponentWriter;
use std::fs::File;
use std::io::BufWriter;
pub struct ManualControls {
    outstream: BufWriter<File>,
    actuator: StubManager<ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs>,
    display: FlightDisplayInterfaceStub,
    control: StubManager<FlightControllerInterfaceCallArgs, FlightControllerInterfaceResultArgs>,
}
// stubs

pub struct FlightDisplayInterfaceStub {
    message_buf_reader: DataPortReader<[char; 30]>,
}

trait FlightControllerInterfaceStub {
    fn get_rate(&self) -> u8;
    fn set_rate(&mut self, rate: u8) -> Result<(), u8>;
    // bool if_display();
    fn set_if_display(&self, flag: bool) -> Result<(), u8>;
}
// context generated for the airsensor
pub struct ManualControlsContext<'a> {
    pub filename: String,
    pub actuator:
        StubManager<ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs>,
    pub message_buf: &'a DataPort<[char; 30]>,
    pub control:
        StubManager<FlightControllerInterfaceCallArgs, FlightControllerInterfaceResultArgs>,
}

// trait implementation
impl<'a> Context for ManualControlsContext<'a> {}

impl BasicComponent for ManualControls {
    fn get_component_name(&self) -> String {
        "ManualControls".to_string()
    }
}
impl ActiveComponent for ManualControls {
    // curstom implementation
    fn run(&mut self) -> Result<(), u8> {
        print!("Manual Control running!");
        Ok(())
    }
}

// stub implementations

impl BasicStub for ManualControls {}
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

impl StubManagerTrait<FlightControllerInterfaceCallArgs, FlightControllerInterfaceResultArgs>
    for StubManager<FlightControllerInterfaceCallArgs, FlightControllerInterfaceResultArgs>
{
    fn dispatch(
        &self,
        call_args: FlightControllerInterfaceCallArgs,
    ) -> FlightControllerInterfaceResultArgs {
        match call_args {
            FlightControllerInterfaceCallArgs::GetRate {} => {
                // write to port
                self.writechannel.write_value(call_args);
                // wait for results
                print!("waiting for response from elevatoractuator");
                while !self.readchannel.is_ready() {}
                if let Some(result) = self.readchannel.read_value() {
                    // making sure result is the correct type
                    if let FlightControllerInterfaceResultArgs::GetRate(_) = *result {
                        /**
                         * Very important!!!!
                         */
                        self.readchannel.reset();
                        (*result).clone()
                    } else {
                        eprint!("reading wrong result type");
                        FlightControllerInterfaceResultArgs::None
                    }
                } else {
                    eprint!("reading empty result type");
                    FlightControllerInterfaceResultArgs::None
                }
            }
            FlightControllerInterfaceCallArgs::SetRate { rate } => {
                // write to port
                self.writechannel.write_value(call_args);
                // wait for results
                print!("waiting for response from elevatoractuator");
                while !self.readchannel.is_ready() {}
                if let Some(result) = self.readchannel.read_value() {
                    // making sure result is the correct type
                    if let FlightControllerInterfaceResultArgs::SetRate(_) = *result {
                        (*result).clone()
                    } else {
                        eprint!("reading wrong result type");
                        FlightControllerInterfaceResultArgs::None
                    }
                } else {
                    eprint!("reading empty result type");
                    FlightControllerInterfaceResultArgs::None
                }
            }
            FlightControllerInterfaceCallArgs::SetIfDisplay { flag } => {
                // write to port
                self.writechannel.write_value(call_args);
                // wait for results
                print!("waiting for response from elevatoractuator");
                while !self.readchannel.is_ready() {}
                if let Some(result) = self.readchannel.read_value() {
                    // making sure result is the correct type
                    if let FlightControllerInterfaceResultArgs::SetIfDisplay(_) = *result {
                        (*result).clone()
                    } else {
                        eprint!("reading wrong result type");
                        FlightControllerInterfaceResultArgs::None
                    }
                } else {
                    eprint!("reading empty result type");
                    FlightControllerInterfaceResultArgs::None
                }
            }
            _ => {
                eprint!("dispatch encounters None argument!");
                FlightControllerInterfaceResultArgs::None
            }
        }
    }
}

impl FlightControllerInterfaceStub for ManualControls {
    fn get_rate(&self) -> u8 {
        if let FlightControllerInterfaceResultArgs::GetRate(result) = self
            .control
            .dispatch(FlightControllerInterfaceCallArgs::GetRate {})
        {
            result
        } else {
            0
        }
    }
    fn set_rate(&mut self, rate: u8) -> Result<(), u8> {
        if let FlightControllerInterfaceResultArgs::SetRate(result) = self
            .control
            .dispatch(FlightControllerInterfaceCallArgs::SetRate { rate })
        {
            result
        } else {
            Err(1)
        }
    }
    // bool if_display();
    fn set_if_display(&self, flag: bool) -> Result<(), u8> {
        if let FlightControllerInterfaceResultArgs::SetIfDisplay(result) = self
            .control
            .dispatch(FlightControllerInterfaceCallArgs::SetIfDisplay { flag })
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
            outstream: BufWriter::new(File::open(context.filename).expect("Failed to open file")),
            actuator: context.actuator,
            display: FlightDisplayInterfaceStub {
                message_buf_reader: context.message_buf.reader(),
            },
            control: context.control,
        }
    }
}
