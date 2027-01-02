use crate::{Component, Ecs, entity::Entity, storage::{EcsStorage, sparse_set::SparseSet}};

pub trait ReadOnlyQueryItem: QueryItem {}

pub trait QueryItem {
    type ItemType;
    type Item<'q>;
    type StoragePtr: Copy;
    fn fetch_storage(ecs: &Ecs) -> Option<Self::StoragePtr>;
    fn storage_ptr_to_dyn_storage(storage_ptr: Option<Self::StoragePtr>) -> Option<*mut dyn EcsStorage>;
    unsafe fn storage_entity_to_item<'q>(storage_ptr: Option<Self::StoragePtr>, entity: Entity) -> Option<Self::Item<'q>>;
}


impl<T: Component> ReadOnlyQueryItem for &T {}
impl<T: Component> QueryItem for &T {
    type ItemType = T;
    type Item<'q> = &'q T;
    type StoragePtr = *mut <Self::ItemType as Component>::Storage;

    fn fetch_storage(ecs: &Ecs) -> Option<Self::StoragePtr> {
        ecs.get_storage_ptr::<T>()
    }

    fn storage_ptr_to_dyn_storage(storage_ptr: Option<Self::StoragePtr>) -> Option<*mut dyn EcsStorage> {
        storage_ptr.map(|ptr| ptr as *mut dyn EcsStorage)
    }

    unsafe fn storage_entity_to_item<'q>(storage_ptr: Option<Self::StoragePtr>, entity: Entity) -> Option<Self::Item<'q>> {
        let ptr = storage_ptr?;
        let storage = unsafe {ptr.as_mut_unchecked()};
        let component_ptr = storage.component_ptr(entity)?;
        Some(unsafe {component_ptr.cast::<T>().as_ref_unchecked()})
    }
}

impl<T> QueryItem for &mut T where T: Component {
    type ItemType = T;
    type Item<'q> = &'q mut T;
    type StoragePtr = *mut <Self::ItemType as Component>::Storage;

    fn fetch_storage(ecs: &Ecs) -> Option<Self::StoragePtr> {
        ecs.get_storage_ptr::<T>()
    }

    fn storage_ptr_to_dyn_storage(storage_ptr: Option<Self::StoragePtr>) -> Option<*mut dyn EcsStorage> {
        storage_ptr.map(|ptr| ptr as *mut dyn EcsStorage)
    }

    unsafe fn storage_entity_to_item<'q>(storage_ptr: Option<Self::StoragePtr>, entity: Entity) -> Option<Self::Item<'q>> {
        let ptr = storage_ptr?;
        let storage = unsafe {ptr.as_mut_unchecked()};
        let component_ptr = storage.component_ptr(entity)?;
        Some(unsafe {component_ptr.cast::<T>().as_mut_unchecked()})
    }
}

impl ReadOnlyQueryItem for Entity {}
impl QueryItem for Entity {
    type ItemType = Entity;
    type Item<'q> = Entity;
    type StoragePtr = *mut SparseSet<Entity>;

    fn fetch_storage(ecs: &Ecs) -> Option<Self::StoragePtr> {
        Some((&raw const ecs.entities).cast_mut())
    }

    fn storage_ptr_to_dyn_storage(storage_ptr: Option<Self::StoragePtr>) -> Option<*mut dyn EcsStorage> {
        storage_ptr.map(|ptr| ptr as *mut dyn EcsStorage)
    }

    unsafe fn storage_entity_to_item<'q>(storage_ptr: Option<Self::StoragePtr>, entity: Entity) -> Option<Self::Item<'q>> {
        // technically can directly return entity here
        // maybe someone will call this function with an entity that doesn't exist?
        let ptr = storage_ptr?;
        let storage = unsafe {ptr.as_mut_unchecked()};
        storage.component_ptr(entity).map(|_e| entity)
    }
}
