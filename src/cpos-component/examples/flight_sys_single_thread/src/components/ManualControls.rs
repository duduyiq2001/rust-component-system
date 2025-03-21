use crate::components::ElevatorActuator::{
    ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs,
};
use crate::components::FlightController::{
    ElevatorActuatorInterfaceStub, FlightControllerInterfaceCallArgs,
    FlightControllerInterfaceResultArgs,
};
use component_core::libs::component::{
    ActiveComponent::AsyncActiveComponent, BasicComponent::BasicComponent,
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
use std::fs::OpenOptions;
use std::io::{stdin, BufWriter, Write};

use async_trait::async_trait;
use futures::future::BoxFuture;
use std::os::unix::fs::FileExt;
use std::sync::Arc;
use tokio::io::{self, AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::{spawn, task};
const LOG_ERROR: u8 = 1;

// With this:
unsafe impl Send for ManualControls {}
unsafe impl Sync for ManualControls {}
pub struct ManualControls {
    outstream: File,
    actuator: StubManager<ElevatorActuatorInterfaceCallArgs, ElevatorActuatorInterfaceResultArgs>,
    display: FlightDisplayInterfaceStub,
    control: StubManager<FlightControllerInterfaceCallArgs, FlightControllerInterfaceResultArgs>,
    if_prompt: bool,
}
// stubs

pub struct FlightDisplayInterfaceStub {
    message_buf_reader: DataPortReader<[char; 30]>,
}

trait FlightControllerInterfaceStub {
    fn get_rate(&self) -> u8;
    fn set_rate(&self, rate: u8) -> Result<(), u8>;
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

impl BasicComponent for ManualControls {}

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
                eprintln!("waiting for response from elevatoractuator");
                // while !self.readchannel.is_ready() {}
                if let Some(result) = self.readchannel.read_value() {
                    // making sure result is the correct type
                    if let FlightControllerInterfaceResultArgs::GetRate(_) = *result {
                        /**
                         * Very important!!!!
                         */
                        self.readchannel.reset();
                        return (*result).clone();
                    } else {
                        self.readchannel.reset();
                        eprintln!("reading wrong result type");
                        return FlightControllerInterfaceResultArgs::None;
                    }
                    //clear
                    self.readchannel.reset();
                } else {
                    self.readchannel.reset();
                    eprintln!("reading empty result type");
                    return FlightControllerInterfaceResultArgs::None;
                }
            }
            FlightControllerInterfaceCallArgs::SetRate { rate } => {
                // write to port
                self.writechannel.write_value(call_args);
                // wait for results
                eprintln!("waiting for response from elevatoractuator");
                // while !self.readchannel.is_ready() {}
                if let Some(result) = self.readchannel.read_value() {
                    // making sure result is the correct type
                    if let FlightControllerInterfaceResultArgs::SetRate(_) = *result {
                        self.readchannel.reset();
                        return (*result).clone();
                    } else {
                        self.readchannel.reset();
                        eprintln!("reading wrong result type");
                        return FlightControllerInterfaceResultArgs::None;
                    }
                    //clear
                    self.readchannel.reset();
                } else {
                    self.readchannel.reset();
                    eprintln!("reading empty result type");
                    return FlightControllerInterfaceResultArgs::None;
                }
            }
            FlightControllerInterfaceCallArgs::SetIfDisplay { flag } => {
                // write to port
                self.writechannel.write_value(call_args);
                // wait for results
                eprintln!("waiting for response from elevatoractuator");
                // while !self.readchannel.is_ready() {}
                if let Some(result) = self.readchannel.read_value() {
                    // making sure result is the correct type
                    if let FlightControllerInterfaceResultArgs::SetIfDisplay(_) = *result {
                        self.readchannel.reset();
                        return (*result).clone();
                    } else {
                        self.readchannel.reset();
                        eprintln!("reading wrong result type");
                        return FlightControllerInterfaceResultArgs::None;
                    }
                    //clear
                    self.readchannel.reset();
                } else {
                    self.readchannel.reset();
                    eprintln!("reading empty result type");
                    return FlightControllerInterfaceResultArgs::None;
                }
            }
            _ => {
                self.readchannel.reset();
                eprintln!("dispatch encounters None argument!");
                return FlightControllerInterfaceResultArgs::None;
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
    fn set_rate(&self, rate: u8) -> Result<(), u8> {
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
            outstream: OpenOptions::new()
                .write(true)
                .truncate(true) // This ensures the file is cleared.
                .create(true)
                .open(context.filename)
                .expect("Failed to open file"),
            actuator: context.actuator,
            display: FlightDisplayInterfaceStub {
                message_buf_reader: context.message_buf.reader(),
            },
            control: context.control,
            if_prompt: true,
        }
    }

    /**
     * printing out user prompt
     */
    pub fn provide_prompt() {
        println!("Enter a command:");
        println!("choosing from:");
        println!("a: turning off the display");
        println!("b: setting the display sample rate");
        println!("c: increase angle(pulling up)");
        println!("d: decrease angle(pulling down)");
    }

    pub fn prompt_a() {
        println!("a: on, b: off");
    }

    pub fn prompt_b() {
        println!("type a integer <= 255:");
    }

    pub fn prompt_c() {
        println!("type a floating point number: (above zero)");
    }

    async fn process_input(&self) {
        Self::provide_prompt();
        let choice = async_take_input().await;

        println!("You entered: {}", choice);
        self.handle_choice(choice).await;
    }

    async fn handle_choice(&self, choice: String) {
        Self::provide_prompt();
        match choice.as_str() {
            "a" => {
                Self::prompt_a();
                match async_take_input().await.as_str() {
                    "a" => match self.set_if_display(true) {
                        Ok(()) => {
                            eprintln!("set display succeeded")
                        }
                        Err(e) => {
                            eprintln!("set display failed")
                        }
                    },
                    "b" => match self.set_if_display(false) {
                        Ok(()) => {
                            eprintln!("set display succeeded")
                        }
                        Err(e) => {
                            eprintln!("set display failed")
                        }
                    },
                    _ => {
                        eprintln!("invalid option");
                    }
                }
            }
            "b" => {
                Self::prompt_b();
                match async_take_input().await.parse::<u8>() {
                    Ok(num) => match self.set_rate(num) {
                        Ok(()) => {
                            eprintln!("set rate succeeded")
                        }
                        Err(e) => {
                            eprintln!("set rate failed")
                        }
                    },
                    Err(e) => {
                        eprintln!("invalid option");
                    }
                }
            }
            "c" => {
                Self::prompt_c();
                match async_take_input().await.parse::<f32>() {
                    Ok(num) => match self.raise(num) {
                        Ok(()) => {
                            eprintln!("raise succeeded")
                        }
                        Err(e) => {
                            eprintln!("raise failed")
                        }
                    },
                    Err(e) => {
                        eprintln!("invalid option");
                    }
                }
            }
            "d" => {
                Self::prompt_c();
                match async_take_input().await.parse::<f32>() {
                    Ok(num) => match self.lower(num) {
                        Ok(()) => {
                            eprintln!("lower succeeded")
                        }
                        Err(e) => {
                            eprintln!("lower failed")
                        }
                    },
                    Err(e) => {
                        eprintln!("invalid option");
                    }
                }
            }
            _ => {}
        }
    }

    pub fn display_data(&self) -> Result<(), u8> {
        if self.display.message_buf_reader.is_ready() {
            match self.display.message_buf_reader.read_value() {
                Some(value) => {
                    // char array is a copy type
                    let text: String = (*value).iter().collect();

                    if let Ok(_) = self.outstream.write_all_at(&text.as_bytes(), 0) {
                        if let Ok(_) = self.outstream.sync_all() {
                            return Ok(());
                        } else {
                            eprintln!("data can not be committed");
                            return Err(LOG_ERROR);
                        }
                    } // Start at byte 0
                    eprintln!("data can not be written");

                    return Ok(());
                }
                None => {
                    eprintln!("no data is read");
                    return Ok(());
                }
            }
            // consume the message to allow more messages to be written
            self.display.message_buf_reader.reset();
        }
        Ok(())
    }
}

async fn async_take_input() -> String {
    let mut stdin = BufReader::new(io::stdin()); // Async stdin!
    let mut input = String::new();
    stdin
        .read_line(&mut input)
        .await
        .expect("Failed to read line");
    input.trim().to_string()
}

#[async_trait]
impl AsyncActiveComponent for ManualControls {
    fn async_run(&self) -> Result<(), u8> {
        eprint!("Manual Control running!");

        // else we just need to log console output
        self.display_data()
    }

    async fn async_task(&self) -> Result<(), u8> {
        // check if needs to launch user handle input
        // task
        // check if needs to launch user handle input
        // task
        eprintln!("async task is running!");
        self.process_input().await;
        Ok(())
    }
}
