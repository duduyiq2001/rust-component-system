use std::sync::RwLockReadGuard;
/**
 * Compoent reader should be able to read value
 * and return an option
 */
pub trait ComponentReader<T> {
    fn read_value(&self) -> Option<RwLockReadGuard<'_, T>>;
    fn reset(&mut self);
}

/**
 * Component Writer
 */
pub trait ComponentWriter<T> {
    fn write_value(&self, new_data: T);
}
