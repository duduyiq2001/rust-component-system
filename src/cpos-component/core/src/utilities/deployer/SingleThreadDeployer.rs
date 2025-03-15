use super::BasicDeployer::BasicDeployer;
use crate::libs::component::ActiveComponent::ActiveComponent;

pub struct SingleThreadDeployer {
    // polymorphism
    components: Vec<Box<dyn ActiveComponent>>,
}
impl SingleThreadDeployer {
    pub fn new() -> Self {
        Self {
            components: Vec::<Box<dyn ActiveComponent>>::new(),
        }
    }
    pub fn add_component(self: &mut Self, cp: Box<dyn ActiveComponent>) {
        self.components.push(cp);
    }
}
/**
 * Dynamic dispatching puts a lot of restrictions on
 * component method design and implementations due to rust's
 * strict object safety rule. Developers are welcome to overwrite the
 * deploy method or write their own deployer that's more customized to
 * their own application context
 */
/**
 * especially concerned for components that
 * need to be wrapped with Arc<Mutex>, because for
 * those components that need to be shared among
 * multiple threads running different tasks, a mutex
 * must be acquired before calling the run method, which
 * essentially enforces those tasks to be ran sequentially.
 *
 * I am thinking for arc mutex components, a custom deployer needs to
 * be implemented to store each component as a member of the struct
 * rather in a vector, because "object safety" will unfortunately put restrictions
 * on developers' code
 *
 * I also think it's a good idea if the application developer just hardcode
 * the deployment in main (e.g calling each component's run method in a loop)
 *
 * I realize that a generic deployer class is sometimes an unnecessary abstraction
 */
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
