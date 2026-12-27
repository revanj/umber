use std::marker::PhantomData;

use crate::{Component, Ecs, entity::Entity, storage::EcsStorage};

pub trait StoragePtrs {
}

pub trait QueryItem {
    type ComponentPtr;
    type StoragePtr;
}

pub trait QueryTuple {
    type StoragePtrs: StoragePtrs;
    type Item;
    fn fetch(ecs: &Ecs) -> Self::StoragePtrs;
    fn shortest(ptrs: &Self::StoragePtrs) -> *mut dyn EcsStorage;
    fn fetch_entity(ptrs: &Self::StoragePtrs, entity: Entity) -> Option<Self::Item>;
}
pub trait QueryTupleMut: QueryTuple {
    type ItemMut;
    fn fetch_entity_mut(ptrs: &Self::StoragePtrs, entity: Entity) -> Option<Self::Item>;
}

impl<T: Component> QueryItem for &T {
    type ComponentPtr = *mut T;
    type StoragePtr = *mut T::Storage;
}
impl<T: Component> QueryItem for &mut T {
    type ComponentPtr = *mut T;
    type StoragePtr = *mut T::Storage;
}

pub struct QueryBorrow<'ecs, QT: QueryTuple> {
    pub(crate) _phantom: PhantomData<&'ecs Ecs>,
    pub(crate) storage_pointers: QT::StoragePtrs,
    pub(crate) iter_ptr: *mut dyn EcsStorage, 
}

pub struct QueryBorrowIterator<'q, 'ecs, QT: QueryTuple> {
    query: &'q QueryBorrow<'ecs, QT>,
    iterator: Box<dyn Iterator<Item=Entity> + 'q>
}

impl<'q, 'ecs, QT: QueryTuple> Iterator for QueryBorrowIterator<'q, 'ecs, QT> {
    type Item = QT::Item;

    fn next(&mut self) -> Option<Self::Item> {
        let entity = self.iterator.next()?;
        QT::fetch_entity(&self.query.storage_pointers, entity)
    }
}

pub struct QueryBorrowMut<'ecs, QT: QueryTupleMut> {
    pub(crate) _phantom: PhantomData<&'ecs mut Ecs>,
    pub(crate) storage_pointers: QT::StoragePtrs,
    pub(crate) iter_ptr: *mut dyn EcsStorage, 
}


pub struct QueryBorrowMutIterator<'q, 'ecs, QT: QueryTupleMut> {
    query: &'q QueryBorrowMut<'ecs, QT>,
    iterator: Box<dyn Iterator<Item=Entity> + 'q>
}

impl<'q, 'ecs, QT: QueryTupleMut> Iterator for QueryBorrowMutIterator<'q, 'ecs, QT> {
    type Item = QT::Item;

    fn next(&mut self) -> Option<Self::Item> {
        let entity = self.iterator.next()?;
        QT::fetch_entity_mut(&self.query.storage_pointers, entity)
    }
}
