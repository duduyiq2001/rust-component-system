use super::BasicDeployer::BasicDeployer;
use crate::libs::component::ActiveComponent::ActiveComponent;

pub struct SingleThreadDeployer {
    // polymorphism
    components: Vec<Box<dyn ActiveComponent>>,
}
impl SingleThreadDeployer {
    pub fn new() -> Self {
        Self { components: Vec::<Box<dyn ActiveComponent>>::new() }
    }
    pub fn add_component(self: &mut Self, cp: Box<dyn ActiveComponent>) {
        self.components.push(cp);
    }
}
impl BasicDeployer for SingleThreadDeployer {
    fn deploy(self: &mut Self) {
        // call run sequentialy
        let mut idx: usize = 0;
        let length: usize = self.components.len();

        loop {
            self.components[idx].run();
            idx = (idx + 1) % length;
        }
    }
}
