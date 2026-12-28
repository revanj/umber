use std::any::Any;

use crate::entity::Entity;

pub mod sparse_set;

//impl<S: EcsStorageAssoc + 'static> StoragePtr for *mut S {
//    fn cast_dyn(&self) -> *mut dyn EcsStorage {
//        self.cast::<S>()
//    }
//
//    fn cast_dyn_mut(&mut self) -> *mut dyn EcsStorage {
//        self.cast::<S>()
//    }
//}
//
//pub trait StoragePtr {
//    fn cast_dyn(&self) -> *mut dyn EcsStorage;
//    fn cast_dyn_mut(&mut self) -> *mut dyn EcsStorage;
//}
//
//pub trait StoragePtrs {
//    fn shortest(&self) -> *mut dyn EcsStorage;
//}

pub trait EcsStorageAssoc: EcsStorage {
    fn new() -> Self;
}

pub trait EcsStorage {
    // this also may be null!!
    fn get_component_ptr(&self, entity: Entity) -> *mut dyn Any; 
}

