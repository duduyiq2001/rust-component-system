use crate::libs::context::Context::Context;
pub trait BasicComponent {
    fn get_component_name(&self) -> String;
    // fn initialize<T: Context>(context: &T) -> Self where Self: Sized;
}
