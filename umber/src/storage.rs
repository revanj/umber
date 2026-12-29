use std::any::Any;

use crate::entity::Entity;

pub mod sparse_set;

pub trait EcsStorageAssoc: EcsStorage {
    fn new() -> Self;
}

pub trait EcsStorage {
    fn get_component_ptr(&self, entity: Entity) -> Option<*mut dyn Any>; 
}

