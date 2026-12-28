use std::marker::PhantomData;

use crate::{Component, Ecs, entity::Entity, storage::{EcsStorage, StoragePtr}};


pub trait QueryItem {
    type ComponentPtr;
    type ItemType;
    type Item<'q>;
    type StoragePtr: StoragePtr;
    fn fetch_storage(ecs: &Ecs) -> Self::StoragePtr;
    fn fetch_storage_dyn(ecs: &Ecs) -> *mut dyn EcsStorage;
    unsafe fn from_ptr<'q>(ptr: *mut Self::ItemType) -> Self::Item<'q>;
}
pub trait QueryItemMut: QueryItem {
    type ItemMut<'q>;
    fn fetch_storage_mut(ecs: &mut Ecs) -> Self::StoragePtr;
    fn fetch_storage_dyn_mut(ecs: &mut Ecs) -> *mut dyn EcsStorage;
}

pub trait QueryTuple {
    type StoragePtrs;
    type Item<'q>;
    fn fetch(ecs: &Ecs) -> Self::StoragePtrs;
    unsafe fn shortest(ptrs: &Self::StoragePtrs) -> *mut dyn EcsStorage;
    unsafe fn fetch_entity<'q>(ptrs: &Self::StoragePtrs, entity: Entity) -> Option<Self::Item<'q>>;
}
pub trait QueryTupleMut: QueryTuple {
    type ItemMut<'q>;
    fn fetch_entity_mut<'q>(ptrs: &Self::StoragePtrs, entity: Entity) -> Option<Self::ItemMut<'q>>;
}

impl<T: Component> QueryItem for &T {
    type ItemType = T;
    type Item<'q> = &'q T;
    type ComponentPtr = *mut T;
    type StoragePtr = *mut T::Storage;

    fn fetch_storage(ecs: &Ecs) -> Self::StoragePtr {
        ecs.get_storage_ptr::<T>()
    }

    fn fetch_storage_dyn(ecs: &Ecs) -> *mut dyn EcsStorage {
        ecs.get_storage_dyn_ptr::<T>()
    }


    unsafe fn from_ptr<'q>(ptr: *mut Self::ItemType) -> Self::Item<'q> {
        unsafe {ptr.as_ref_unchecked()}
    }
}

impl<T: Component> QueryItem for &mut T {
    type ComponentPtr = *mut T;
    type ItemType = T;
    type Item<'q> = &'q T;
    type StoragePtr = *mut T::Storage;

    fn fetch_storage(ecs: &Ecs) -> Self::StoragePtr {
        ecs.get_storage_ptr::<T>()
    }

    fn fetch_storage_dyn(ecs: &Ecs) -> *mut dyn EcsStorage {
        ecs.get_storage_dyn_ptr::<T>()
    }

    unsafe fn from_ptr<'q>(ptr: *mut Self::ItemType) -> Self::Item<'q> {
        unsafe {ptr.as_ref_unchecked()}
    }
}

impl<T: Component> QueryItemMut for &mut T {
    type ItemMut<'q> = &'q mut T;

    fn fetch_storage_mut(ecs: &mut Ecs) -> Self::StoragePtr {
        ecs.get_storage_ptr_mut::<T>()
    }

    fn fetch_storage_dyn_mut(ecs: &mut Ecs) -> *mut dyn EcsStorage {
        ecs.get_storage_dyn_ptr_mut::<T>()
    }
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
    type Item = QT::Item<'q>;

    fn next(&mut self) -> Option<Self::Item> {
        let entity = self.iterator.next()?;
        unsafe {
            QT::fetch_entity(&self.query.storage_pointers, entity)
        }
    }
}

pub struct QueryBorrowMut<'ecs, QT: QueryTupleMut> {
    pub(crate) _phantom: PhantomData<&'ecs mut Ecs>,
    pub(crate) storage_pointers: QT::StoragePtrs,
    pub(crate) iter_ptr: *mut dyn EcsStorage, 
}


pub struct QueryBorrowMutIterator<'q, 'ecs, QT: QueryTupleMut> {
    query: &'q mut QueryBorrowMut<'ecs, QT>,
    iterator: Box<dyn Iterator<Item=Entity> + 'q>
}

impl<'q, 'ecs, QT: QueryTupleMut> Iterator for QueryBorrowMutIterator<'q, 'ecs, QT> {
    type Item = QT::ItemMut<'q>;

    fn next(&mut self) -> Option<Self::Item> {
        let entity = self.iterator.next()?;
        QT::fetch_entity_mut(&self.query.storage_pointers, entity)
    }
}

impl<A: QueryItem> QueryTuple for (A,) {
    type StoragePtrs = (A::StoragePtr,);
    type Item<'q> = (A::Item<'q>,);

    fn fetch(ecs: &Ecs) -> Self::StoragePtrs {
        (A::fetch_storage(ecs),)
    }

    unsafe fn shortest(ptrs: &Self::StoragePtrs) -> *mut dyn EcsStorage {
        ptrs.0.cast_dyn()
    }

    unsafe fn fetch_entity<'q>(ptrs: &Self::StoragePtrs, entity: Entity) -> Option<Self::Item<'q>> {
        let a_ref = unsafe {ptrs.0.cast_dyn().as_ref_unchecked()};
        let component_ptr = a_ref.get_component_ptr(entity);
        if component_ptr.is_null() {
            None
        } else {
            unsafe {
                Some((A::from_ptr(component_ptr.cast::<A::ItemType>()),))
            }
        }
    }
}
