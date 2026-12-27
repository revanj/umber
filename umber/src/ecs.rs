use std::{any::{Any, TypeId}, collections::hash_map::Entry, marker::PhantomData};
use crate::{Component, component::{AddRemove, Get, GetMut}, entity::Entity, handle::{GlobalHandle, Handle}, storage::EcsStorageAssoc};
use foldhash::{HashMap, HashMapExt};
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};

pub struct Ecs {
    counter: AtomicU32,
    entities: Vec<Entity>,
    globals: HashMap<TypeId, Box<dyn Any>>,

    // This stores the TypeId of the Storage, not the Component!! - rj
    storages: HashMap<TypeId, Box<dyn Any>>,
} impl Ecs {
    pub fn new() -> Self {
        Self {
            counter: AtomicU32::new(0),
            entities: Vec::new(),
            globals: HashMap::new(),
            storages: HashMap::new(),
        }
    }

    pub fn new_entity(&mut self) -> Entity {
        let ett = Entity::new(
            self.counter.fetch_add(1, SeqCst), 0);
        self.entities.push(ett);
        ett
    }

    pub fn add_global<T: 'static>(&mut self, value: T) -> GlobalHandle<T> {
        self.globals.insert(TypeId::of::<T>(), Box::new(value));
        GlobalHandle { _phantom: PhantomData }
    }

    pub fn get_global<T: Component>(&self) -> &T {
        let type_name = std::any::type_name::<T>();
        let dyn_global = self.globals.get(&TypeId::of::<T>())
            .unwrap_or_else(|| panic!("no global variable of type {type_name}"));

        dyn_global.downcast_ref::<T>()
            // this panic will never happen
            .unwrap_or_else(|| panic!("failed to cast dyn global to type {type_name}"))
    }

    pub fn get_global_mut<T: Component>(&mut self) -> &mut T {
        let type_name = std::any::type_name::<T>();

        let dyn_global = self.globals.get_mut(&TypeId::of::<T>())
            .unwrap_or_else(|| panic!("no global variable of type {type_name}"));
        dyn_global.downcast_mut::<T>()
            // again, this panic will never happen
            .unwrap_or_else(|| panic!("failed to cast dyn resource to type {type_name}"))
    }

    pub fn add<T: Component>(&mut self, entity: Entity, component: T) -> Handle<T> 
    where T::Storage: AddRemove<T>
    {
        let storage_id = TypeId::of::<T::Storage>();
        let container = self.storages.entry(storage_id)
            .or_insert(Box::new(T::Storage::new()));
        container.downcast_mut::<T::Storage>().unwrap().add(entity, component);
        Handle {
            entity,
            _phantom: PhantomData
        }
    }

    pub fn remove<T: Component>(&mut self, entity: Entity) 
    where T::Storage: AddRemove<T>
    {
        let storage_id = TypeId::of::<T::Storage>();
        if let Entry::Occupied(mut container)  = self.storages.entry(storage_id) {
            container.get_mut().downcast_mut::<T::Storage>().unwrap().remove(entity);
        }
    }
    pub fn remove_by_handle<T: Component>(&mut self, handle: Handle<T>) 
    where T::Storage: AddRemove<T>
    {
        self.remove::<T>(handle.entity());
    }

    pub fn get<T: Component>(&self, entity: Entity) -> &T where T::Storage: Get<T> {
        let storage_id = TypeId::of::<T::Storage>();
        self.storages[&storage_id].downcast_ref::<T::Storage>().unwrap().get(entity)
    }
    pub fn get_by_handle<T: Component>(&self, handle: Handle<T>) -> &T where T::Storage: Get<T> {
        let storage_id = TypeId::of::<T::Storage>();
        self.storages[&storage_id].downcast_ref::<T::Storage>().unwrap().get(handle.entity)
    }
    pub fn get_mut<T: Component>(&mut self, entity: Entity) -> &mut T where T::Storage: GetMut<T> {
        let storage_id = TypeId::of::<T::Storage>();
        self.storages.get_mut(&storage_id).unwrap()
            .downcast_mut::<T::Storage>().unwrap().get_mut(entity)
    }
    pub fn get_mut_by_handle<T: Component>(&mut self, handle: Handle<T>) -> &mut T where T::Storage: GetMut<T> {
        let storage_id = TypeId::of::<T::Storage>();
        self.storages.get_mut(&storage_id).unwrap()
            .downcast_mut::<T::Storage>().unwrap().get_mut(handle.entity)
    }

}

impl Default for Ecs {
    fn default() -> Self {
        Self::new()
    }
} 
