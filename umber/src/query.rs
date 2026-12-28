use std::marker::PhantomData;

use crate::{Component, Ecs, entity::Entity, storage::{EcsStorage}};

pub trait ReadOnlyQuery {}

pub trait QueryItem {
    type ItemType: Component;
    type Item<'q>;
    type ItemMut<'q>;
    fn fetch_storage(ecs: &Ecs) -> Option<*mut <Self::ItemType as Component>::Storage>;
    unsafe fn from_ptr<'q>(ptr: *mut Self::ItemType) -> Self::Item<'q>;
}

pub trait QueryTuple {
    type StoragePtrs;
    type Item<'q>;
    fn fetch(ecs: &Ecs) -> Self::StoragePtrs;
    unsafe fn shortest(ptrs: &Self::StoragePtrs) -> Option<*mut dyn EcsStorage>;
    unsafe fn fetch_entity<'q>(ptrs: &Self::StoragePtrs, entity: Entity) -> Option<Self::Item<'q>>;
}

impl<T: Component> QueryItem for &T {
    type ItemType = T;
    type Item<'q> = &'q T;
    type ItemMut<'q> = &'q T;

    fn fetch_storage(ecs: &Ecs) -> Option<*mut <Self::ItemType as Component>::Storage> {
        ecs.get_storage_ptr::<T>()
    }

    unsafe fn from_ptr<'q>(ptr: *mut Self::ItemType) -> Self::Item<'q> {
        unsafe {ptr.as_ref_unchecked()}
    }
}

impl<T: Component> QueryItem for &mut T {
    type ItemType = T;
    type Item<'q> = &'q T;
    type ItemMut<'q> = &'q mut T;

    fn fetch_storage(ecs: &Ecs) -> Option<*mut <Self::ItemType as Component>::Storage> {
        ecs.get_storage_ptr::<T>()
    }

    unsafe fn from_ptr<'q>(ptr: *mut Self::ItemType) -> Self::Item<'q> {
        unsafe {ptr.as_ref_unchecked()}
    }
}

pub struct QueryBorrow<'ecs, QT: QueryTuple> {
    pub(crate) _phantom: PhantomData<&'ecs Ecs>,
    pub(crate) storage_pointers: QT::StoragePtrs,
    pub(crate) iter_ptr: Option<*mut dyn EcsStorage>, 
}

pub struct QueryBorrowIterator<'q, 'ecs, QT: QueryTuple> {
    query: &'q QueryBorrow<'ecs, QT>,
    iterator: Box<dyn Iterator<Item=Entity> + 'q>
}

impl<'q, 'ecs, QT: QueryTuple> Iterator for QueryBorrowIterator<'q, 'ecs, QT> {
    type Item = QT::Item<'q>;
    fn next(&mut self) -> Option<Self::Item> {
        for entity in self.iterator.by_ref() {
            if let Some(item) = unsafe {QT::fetch_entity(&self.query.storage_pointers, entity)}
            {
                return Some(item);
            }
        }
        None
    }
}

pub struct QueryBorrowMut<'ecs, QT: QueryTuple> {
    pub(crate) _phantom: PhantomData<&'ecs mut Ecs>,
    pub(crate) storage_pointers: QT::StoragePtrs,
    pub(crate) iter_ptr: Option<*mut dyn EcsStorage>, 
}


pub struct QueryBorrowMutIterator<'q, 'ecs, QT: QueryTuple> {
    query: &'q mut QueryBorrowMut<'ecs, QT>,
    iterator: Box<dyn Iterator<Item=Entity> + 'q>
}

impl<'q, 'ecs, QT: QueryTuple> Iterator for QueryBorrowMutIterator<'q, 'ecs, QT> {
    type Item = QT::Item<'q>;

    fn next(&mut self) -> Option<Self::Item> {
        let entity = self.iterator.next()?;
        unsafe { QT::fetch_entity(&self.query.storage_pointers, entity)}
    }
}

impl<A: QueryItem> QueryTuple for (A,) {
    type StoragePtrs = (Option<*mut <A::ItemType as Component>::Storage>,);
    type Item<'q> = (A::Item<'q>,);

    fn fetch(ecs: &Ecs) -> Self::StoragePtrs {
        (A::fetch_storage(ecs),)
    }

    unsafe fn shortest(ptrs: &Self::StoragePtrs) -> Option<*mut dyn EcsStorage> {
        ptrs.0.map(|ptr| ptr as *mut dyn EcsStorage)
    }

    unsafe fn fetch_entity<'q>(ptrs: &Self::StoragePtrs, entity: Entity) -> Option<Self::Item<'q>> {
        if let Some(ptr) = ptrs.0 {
            let storage = unsafe {ptr.as_ref_unchecked()};
            let component_ptr = storage.get_component_ptr(entity);
            Some((unsafe {A::from_ptr(component_ptr.cast())},))
        } else {None}
    }
}
