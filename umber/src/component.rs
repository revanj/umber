use crate::{entity::Entity, storage::{EcsStorageAssoc, StoragePtr}};


pub trait Component: 'static {
    // tells the Ecs what to cast the dyn EcsContainer into
    type Storage: EcsStorageAssoc;
    
}

pub trait Get<T: Component> {
    fn get(&self, entity: Entity) -> &T;
}
pub trait GetMut<T: Component>: Get<T> {
    fn get_mut(&mut self, entity: Entity) -> &mut T;
}
pub trait AddRemove<T> {
    fn add(&mut self, entity: Entity, value: T); 
    fn remove(&mut self, entity: Entity); 
}
