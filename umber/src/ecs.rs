use std::{any::{Any, TypeId}, collections::hash_map::Entry, marker::PhantomData};
use crate::{Component, component::{AddRemove, Get, GetMut}, entity::Entity, handle::{GlobalHandle, Handle}, query::{QueryBorrowMut, query_tuple::{QueryTuple, ReadOnlyQueryTuple}}, storage::sparse_set::SparseSet};
use foldhash::{HashMap, HashMapExt};
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};

pub struct Ecs {
    counter: AtomicU32,
    pub(crate) entities: SparseSet<Entity>,

    // pointers are Copy which skips the macro get_disjoint_mut dance
    globals: HashMap<TypeId, *mut dyn Any>,
    // This stores the TypeId of the Storage, not the Component!! - rj
    storages: HashMap<TypeId, *mut dyn Any>,
} impl Ecs {
    pub fn new() -> Self {
        Self {
            counter: AtomicU32::new(0),
            entities: SparseSet::new(),
            globals: HashMap::new(),
            storages: HashMap::new(),
        }
    }

    pub fn new_entity(&mut self) -> Entity {
        let ett = Entity::new(
            self.counter.fetch_add(1, SeqCst), 0);
        self.entities.insert(ett, ett);
        ett
    }

    pub fn add_global<T: 'static>(&mut self, value: T) -> GlobalHandle<T> {
        self.globals.insert(TypeId::of::<T>(), Box::into_raw(Box::new(value)));
        GlobalHandle { _phantom: PhantomData }
    }

    pub fn get_global<T: 'static>(&self) -> &T {
        let type_name = std::any::type_name::<T>();
        let dyn_global = self.globals.get(&TypeId::of::<T>())
            .unwrap_or_else(|| panic!("no global variable of type {type_name}"));

        unsafe{dyn_global.cast::<T>().as_ref_unchecked()}
    }

    pub fn get_global_mut<T: Component>(&mut self) -> &mut T {
        let type_name = std::any::type_name::<T>();

        let dyn_global = self.globals.get_mut(&TypeId::of::<T>())
            .unwrap_or_else(|| panic!("no global variable of type {type_name}"));

        unsafe {dyn_global.cast::<T>().as_mut_unchecked()}
    }

    pub fn add<T: Component>(&mut self, entity: Entity, component: T) -> Handle<T> 
    where T::Storage: AddRemove<T>
    {
        let storage_id = TypeId::of::<T::Storage>();
        let container = self.storages.entry(storage_id)
            .or_insert_with(|| Box::into_raw(Box::new(T::Storage::default())));
        
        unsafe {container.cast::<T::Storage>().as_mut_unchecked()}
            .add(entity, component);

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
            let storage_ptr = container.get_mut().cast::<T::Storage>();
            let storage = unsafe {storage_ptr.as_mut_unchecked()};
            storage.remove(entity);
        }
    }
    pub fn remove_by_handle<T: Component>(&mut self, handle: Handle<T>) 
    where T::Storage: AddRemove<T>
    {
        self.remove::<T>(handle.entity());
    }

    pub fn get<T: Component>(&self, entity: Entity) -> &T
    where T::Storage: Get<T>
    {
        let storage_id = TypeId::of::<T::Storage>();
        let storage_ptr = self.storages[&storage_id].cast::<T::Storage>();
        let storage = unsafe {storage_ptr.as_ref_unchecked()};
        storage.get(entity)
    }

    pub fn get_by_handle<T>(&self, handle: Handle<T>) -> &T 
    where T: Component, T::Storage: Get<T>
    {
        self.get::<T>(handle.entity)
    }

    pub fn get_mut<T>(&mut self, entity: Entity) -> &mut T
    where T: Component, T::Storage: GetMut<T>
    {
        let storage_id = TypeId::of::<T::Storage>();
        let storage_ptr = self.storages[&storage_id].cast::<T::Storage>();
        let storage = unsafe {storage_ptr.as_mut_unchecked()};
        storage.get_mut(entity)
    }
    pub fn get_mut_by_handle<T>(&mut self, handle: Handle<T>) -> &mut T
    where T: Component, T::Storage: GetMut<T>
    {
        self.get_mut::<T>(handle.entity)
    }

    pub(crate) fn get_storage_ptr<T: Component>(&self) -> Option<*mut T::Storage> {
        self.storages.get(&TypeId::of::<T::Storage>()).map(|ptr| ptr.cast())
    }

    pub fn query_mut<QT: QueryTuple>(&self) -> QueryBorrowMut<'_, QT> {
        let ptrs = QT::fetch(self);
        let shortest = unsafe {QT::shortest(&ptrs)};
        
        QueryBorrowMut {
            _phantom: PhantomData,
            storage_pointers: ptrs,
            iter_ptr: shortest,
        }
    }
    pub fn query<QT: ReadOnlyQueryTuple>(&self) -> QueryBorrowMut<'_, QT> {
        let ptrs = QT::fetch(self);
        let shortest = unsafe {QT::shortest(&ptrs)};
        
        QueryBorrowMut {
            _phantom: PhantomData,
            storage_pointers: ptrs,
            iter_ptr: shortest,
        }
    }
}

impl Default for Ecs {
    fn default() -> Self {
        Self::new()
    }
} 
