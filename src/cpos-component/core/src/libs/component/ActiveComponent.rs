use super::BasicComponent::BasicComponent;
pub trait ActiveComponent: BasicComponent {
    // run method should return results
    fn run(&mut self) -> Result<(), u8>;
    fn is_active(&self) -> bool {
        return true;
    }
}
