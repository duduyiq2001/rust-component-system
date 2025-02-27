use component_core::libs::component::{
    ActiveComponent::ActiveComponent,
    BasicComponent::BasicComponent,
};
use component_core::libs::context::Context::Context;
use component_core::libs::connector::DataPort::{ DataPort, DataPortWriter };
use component_core::libs::faucet::BasicFaucet::BasicFaucet;
// attribute struct
pub struct AirDataSensor {
    altitute: f32,
    airspeed: f32,
    sensor_if: AirDataSensorInterface,
}

// context generated for the airsensor
// context specify what resources the component need to acquire
pub struct AirDataSensorContext<'a> {
    pub altitute: f32,
    pub airspeed: f32,
    pub alt_buf: &'a DataPort<f32>,
    pub alr_buf: &'a DataPort<f32>,
}

// faucet interfaces
struct AirDataSensorInterface {
    alt_buf_writer: DataPortWriter<f32>,
    air_buf_writer: DataPortWriter<f32>,
}
// stubs

// trait implementations
impl BasicFaucet for AirDataSensorInterface {}

impl<'a> Context for AirDataSensorContext<'a> {}

impl BasicComponent for AirDataSensor {}
impl ActiveComponent for AirDataSensor {
    // curstom implementation
    fn run(&mut self) -> Result<(), u8> {
        /**
        custom run logic
        */
        print!("Airdatase running!");
        Ok(())
    }
}

impl AirDataSensor {
    pub fn initialize(context: AirDataSensorContext) -> Self {
        AirDataSensor {
            altitute: context.altitute,
            airspeed: context.airspeed,
            sensor_if: AirDataSensorInterface {
                alt_buf_writer: context.alt_buf.writer(),
                // Make sure the field names match!
                air_buf_writer: context.alr_buf.writer(),
            },
        }
    }
        /**
         ** user custom helper functions
         */


}

// implememt the recieving end component with a queue of
// data messages
// sleep on condition variable
// another thread can signal the condition variable to
// wake up the waiting thread

// do a passive version
// simulate message passing with single thread
