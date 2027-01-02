pub mod query_item;
pub mod query_tuple;

use std::marker::PhantomData;
use crate::{Ecs, entity::Entity, query::{query_tuple::QueryTuple}, storage::EcsStorage};

pub struct QueryBorrow<'ecs, QT: QueryTuple> {
    pub(crate) _phantom: PhantomData<&'ecs Ecs>,
    pub(crate) storage_pointers: QT::StoragePtrs,
    pub(crate) iter_ptr: Option<*mut dyn EcsStorage>, 
}

pub struct QueryBorrowIterator<'ecs, QT: QueryTuple> {
    _phantom: PhantomData<&'ecs Ecs>,
    storage_pointers: QT::StoragePtrs,
    iterator: Box<dyn Iterator<Item=Entity> + 'ecs>
}
impl<'ecs, QT: QueryTuple> IntoIterator for &QueryBorrow<'ecs, QT> {
    type Item = QT::Item<'ecs>;
    type IntoIter = QueryBorrowIterator<'ecs, QT>;

    fn into_iter(self) -> Self::IntoIter {
        let iterator = if let Some(storage_ptr) = self.iter_ptr {
            unsafe {storage_ptr.as_ref_unchecked()}.entities()
        } else {
            Box::new(std::iter::empty())
        };
        QueryBorrowIterator {
            _phantom: PhantomData,
            storage_pointers: self.storage_pointers,
            iterator,
        }
    }
}
impl<'ecs, QT: QueryTuple> IntoIterator for QueryBorrow<'ecs, QT> {
    type Item = QT::Item<'ecs>;
    type IntoIter = QueryBorrowIterator<'ecs, QT>;

    fn into_iter(self) -> Self::IntoIter {
        (&self).into_iter()
    }
}

impl<'ecs, QT: QueryTuple> Iterator for QueryBorrowIterator<'ecs, QT> {
    type Item = QT::Item<'ecs>;
    fn next(&mut self) -> Option<Self::Item> {
        for entity in self.iterator.by_ref() {
            if let Some(item) = unsafe {QT::fetch_entity(&self.storage_pointers, entity)}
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

impl<'q, 'ecs, QT: QueryTuple> IntoIterator for &'q mut QueryBorrowMut<'ecs, QT> {
    type Item = QT::Item<'q>;
    type IntoIter = QueryBorrowMutIterator<'q, QT>;

    fn into_iter(self) -> Self::IntoIter {
        let iterator = if let Some(storage_ptr) = self.iter_ptr {
            unsafe {storage_ptr.as_ref_unchecked()}.entities()
        } else {
            Box::new(std::iter::empty())
        };
        QueryBorrowMutIterator {
            _phantom: PhantomData,
            storage_pointers: self.storage_pointers,
            iterator,
        }
    }
}
impl<'ecs, QT: QueryTuple> IntoIterator for QueryBorrowMut<'ecs, QT> {
    type Item = QT::Item<'ecs>;
    type IntoIter = QueryBorrowMutIterator<'ecs, QT>;

    fn into_iter(self) -> Self::IntoIter {
        let iterator = if let Some(storage_ptr) = self.iter_ptr {
            unsafe {storage_ptr.as_ref_unchecked()}.entities()
        } else {
            Box::new(std::iter::empty())
        };
        QueryBorrowMutIterator {
            _phantom: PhantomData,
            storage_pointers: self.storage_pointers,
            iterator,
        }
    }
}

pub struct QueryBorrowMutIterator<'ecs, QT: QueryTuple> {
    _phantom: PhantomData<&'ecs mut Ecs>,
    storage_pointers: QT::StoragePtrs,
    iterator: Box<dyn Iterator<Item=Entity> + 'ecs>
}

impl<'ecs, QT: QueryTuple> Iterator for QueryBorrowMutIterator<'ecs, QT> {
    type Item = QT::Item<'ecs>;
    fn next(&mut self) -> Option<Self::Item> {
        for entity in self.iterator.by_ref() {
            if let Some(item) = unsafe {QT::fetch_entity(&self.storage_pointers, entity)}
            {
                return Some(item);
            }
        }
        None
    }
}

