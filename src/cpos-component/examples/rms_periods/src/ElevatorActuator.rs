use component_core::libs::component::ActiveComponent::{
    PeriodBasedActiveComponent, PeriodChangeRequest,
};
use component_core::libs::component::BasicComponent::BasicComponent;
use component_core::libs::connector::MultiSlotPort::MultiSlotPortWriter;
use component_core::libs::context::Context::MetaContext;
use std::sync::Arc;
use std::time::Duration;

pub struct ElevatorActuator {
    metadata: MetaContext,
    request_writer: Option<MultiSlotPortWriter<PeriodChangeRequest>>,
}

impl ElevatorActuator {
    pub fn initialize(metacontext: MetaContext) -> Self {
        ElevatorActuator {
            metadata: metacontext,
            request_writer: None,
        }
    }
}

impl BasicComponent for ElevatorActuator {
    fn get_component_name(&self) -> String {
        self.metadata.name.clone()
    }
}

impl PeriodBasedActiveComponent for ElevatorActuator {
    fn run(&mut self) -> Result<(), u8> {
        // println!("ElevatorActuator ran!");
        Ok(())
    }

    fn period(&self) -> Duration {
        self.metadata.period
    }

    fn execution_time(&self) -> Duration {
        self.metadata.execution_time
    }

    fn get_request_writer(&self) -> Option<&MultiSlotPortWriter<PeriodChangeRequest>> {
        self.request_writer.as_ref()
    }

    fn set_request_writer(&mut self, writer: MultiSlotPortWriter<PeriodChangeRequest>) {
        self.request_writer = Some(writer);
    }

    fn modify_period(&mut self, new_period: Duration) {
        self.metadata.period = new_period;
        println!(
            "Component {} period changed to {:?}",
            self.get_component_name(),
            new_period
        );
    }
}
