use component_core::libs::component::ActiveComponent::{
    DualPeriodAsyncComponent, PeriodChangeRequest,
};
use component_core::libs::component::BasicComponent::BasicComponent;
use component_core::libs::connector::MultiSlotPort::MultiSlotPortWriter;
use component_core::libs::context::Context::MetaContext;
use std::sync::Arc;
use std::time::Duration;

pub struct ManualController {
    metadata1: MetaContext,
    metadata2: MetaContext,
    request_writer: Option<MultiSlotPortWriter<PeriodChangeRequest>>,
}

impl ManualController {
    pub fn initialize(metacontext1: MetaContext, metacontext2: MetaContext) -> Self {
        ManualController {
            metadata1: metacontext1,
            metadata2: metacontext2,
            request_writer: None,
        }
    }
}

impl BasicComponent for ManualController {
    fn get_component_name(&self) -> String {
        self.metadata1.name.clone()
    }
}

impl DualPeriodAsyncComponent for ManualController {
    fn async_run_part1(&self) -> Result<(), u8> {
        // println!("ManualController part1 ran!");
        Ok(())
    }

    fn async_run_part2(&self) -> Result<(), u8> {
        // println!("ManualController part2 ran!");
        Ok(())
    }

    fn period1(&self) -> Duration {
        self.metadata1.period
    }

    fn period2(&self) -> Duration {
        self.metadata2.period
    }

    fn execution_time1(&self) -> Duration {
        self.metadata1.execution_time
    }

    fn execution_time2(&self) -> Duration {
        self.metadata2.execution_time
    }

    fn get_request_writer(&self) -> Option<&MultiSlotPortWriter<PeriodChangeRequest>> {
        self.request_writer.as_ref()
    }

    fn set_request_writer(&mut self, writer: MultiSlotPortWriter<PeriodChangeRequest>) {
        self.request_writer = Some(writer);
    }

    fn modify_period1(&mut self, new_period: Duration) {
        self.metadata1.period = new_period;
        println!(
            "Component {} part1 period changed to {:?}",
            self.get_component_name(),
            new_period
        );
    }

    fn modify_period2(&mut self, new_period: Duration) {
        self.metadata2.period = new_period;
        println!(
            "Component {} part2 period changed to {:?}",
            self.get_component_name(),
            new_period
        );
    }
}
