use component_core::libs::component::ActiveComponent::{
    PeriodBasedActiveComponent, PeriodChangeRequest, PeriodStrictActiveComponent,
};
use component_core::libs::component::BasicComponent::BasicComponent;
use component_core::libs::connector::MultiSlotPort::MultiSlotPortWriter;
use component_core::libs::context::Context::MetaContext;
use std::sync::Arc;
use std::time::Duration;

pub struct FlightController {
    metadata: MetaContext,
    request_writer: Option<MultiSlotPortWriter<PeriodChangeRequest>>,
    period_options: Arc<Vec<Duration>>,
}

impl FlightController {
    pub fn initialize(metacontext: MetaContext, period_options: Vec<Duration>) -> Self {
        FlightController {
            metadata: metacontext,
            request_writer: None,
            period_options: Arc::new(period_options),
        }
    }
}

impl BasicComponent for FlightController {
    fn get_component_name(&self) -> String {
        self.metadata.name.clone()
    }
}

impl PeriodBasedActiveComponent for FlightController {
    fn run(&mut self) -> Result<(), u8> {
        // Simulate flight control computation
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
        println!("[FlightController] Period changed to {:?}", new_period);
    }
}

impl PeriodStrictActiveComponent for FlightController {
    fn get_period_options(&self) -> Arc<Vec<Duration>> {
        Arc::clone(&self.period_options)
    }
}
