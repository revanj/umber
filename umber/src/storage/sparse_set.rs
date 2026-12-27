use crate::entity::Entity;

pub struct SparseSet<T> {
    sparse: Vec<u32>,
    dense: Vec<(Entity, T)>,
} impl<T> SparseSet<T> {
    const NULL: u32 = u32::MAX;

    pub fn new() -> Self { Self {
        sparse: Vec::new(),
        dense: Vec::new(),
    }}


    pub fn insert(&mut self, entity: Entity, value: T) -> Option<T> {
        let sparse_index = entity.index() as usize;
        if self.sparse.len() <= sparse_index {
            self.sparse.resize(sparse_index + 1, Self::NULL);
        }
        let dense_index = self.sparse[sparse_index];
        if dense_index == Self::NULL {
            self.sparse[sparse_index] = self.dense.len() as u32;
            self.dense.push((entity, value));

            None
        } else {
            let (old_entity, old_value) =
                std::mem::replace(&mut self.dense[dense_index as usize], (entity, value));
            (old_entity == entity).then_some(old_value)
        }
    }

    fn dense_index(&self, entity: Entity) -> Option<usize> {
        let sparse_index = entity.index() as usize;
        // sparse index out of range. no such entity
        let &dense_index = self.sparse.get(sparse_index)?;
        // dense index is MAX, no such entity
        if dense_index == Self::NULL { return None; }
        let dense_index = dense_index as usize;
        if self.dense[dense_index].0 != entity { return None; }

        Some(dense_index)
    }

    pub fn remove(&mut self, entity: Entity) -> Option<T> {
        let dense_index = self.dense_index(entity)?;

        self.sparse[entity.index() as usize] = Self::NULL;
        let ret = self.dense.swap_remove(dense_index).1;

        if let Some(moved) = self.dense.get(dense_index) {
            self.sparse[moved.0.index() as usize] = dense_index as u32;
        }

        Some(ret)
    }

    pub fn contains(&self, entity: Entity) -> bool {
        self.dense_index(entity).is_some()
    }

    pub fn get(&self, entity: Entity) -> Option<&T> {
        let dense_index = self.dense_index(entity)?;
        Some(&self.dense[dense_index].1)
    }

    pub fn get_mut(&mut self, entity: Entity) -> Option<&mut T> {
        let dense_index = self.dense_index(entity)?;
        Some(&mut self.dense[dense_index].1)
    }

    pub fn get_disjoint_mut<const N: usize>(&mut self, indices: [Entity; N]) -> [&mut T; N] {
        let mut usize_indices: [usize; N] = [0; N];
        for i in 0..N {
            usize_indices[i] = indices[i].index() as usize;
        }

        let dense_indices: [&mut u32; N] =
            self.sparse.get_disjoint_mut(usize_indices).unwrap();

        for i in 0..N {
            usize_indices[i] = *dense_indices[i] as usize;
        }

        self.dense.get_disjoint_mut(usize_indices)
            .unwrap().map(|x| &mut(x.1))
    }
    

    pub fn len(&self) -> usize {
        self.dense.len()
    }

    fn iter(&self) -> DenseIterator<'_, T> {
        DenseIterator { slice_iter: self.dense.iter() }
    }

    fn iter_mut(&mut self) -> DenseMutIterator<'_, T> {
        DenseMutIterator { slice_iter: self.dense.iter_mut() }
    }
}

pub struct EntityIterator<'a, T> {
    slice_iter: std::slice::Iter<'a, (Entity, T)>
}
impl <'a, T> Iterator for EntityIterator<'a, T> {
    type Item = Entity;

    fn next(&mut self) -> Option<Self::Item> {
        self.slice_iter.next().map(|(entity, _)| *entity)
    }
}

pub struct EntityComponentIterator<'a, T> {
    slice_iter: std::slice::Iter<'a, (Entity, T)>
}
impl <'a, T> Iterator for EntityComponentIterator<'a, T> {
    type Item = (Entity, &'a T);

    fn next(&mut self) -> Option<Self::Item> {
        self.slice_iter.next().map(|(entity, value)| (*entity, value))
    }
}
impl <'a, T> From<DenseIterator<'a, T>> for EntityComponentIterator<'a, T> {
    fn from(value: DenseIterator<'a, T>) -> Self {
        Self {
            slice_iter: value.slice_iter,
        }
    }
}

pub struct EntityComponentMutIterator<'a, T> {
    slice_iter: std::slice::IterMut<'a, (Entity, T)>
}
impl <'a, T> Iterator for EntityComponentMutIterator<'a, T> {
    type Item = (Entity, &'a mut T);

    fn next(&mut self) -> Option<Self::Item> {
        self.slice_iter.next().map(|(entity, value)| (*entity, value) )
    }
}
impl <'a, T> From<DenseMutIterator<'a, T>> for EntityComponentMutIterator<'a, T> {
    fn from(value: DenseMutIterator<'a, T>) -> Self {
        Self { slice_iter: value.slice_iter }
    }
}

pub struct DenseIterator<'a, T> {
    slice_iter: std::slice::Iter<'a, (Entity, T)>
}

impl<'a, T> Iterator for DenseIterator<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        self.slice_iter.next().map(|(_, value)| value )
    }
}

pub struct DenseMutIterator<'a, T> {
    slice_iter: std::slice::IterMut<'a, (Entity, T)>
}


impl<'a, T> Iterator for DenseMutIterator<'a, T> {
    type Item = &'a mut T;

    fn next(&mut self) -> Option<Self::Item> {
        self.slice_iter.next().map(|(_, value)| value )
    }
}

impl<'a, T> IntoIterator for &'a SparseSet<T> {
    type Item = &'a T;
    type IntoIter = DenseIterator<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut SparseSet<T> {
    type Item = &'a mut T;
    type IntoIter = DenseMutIterator<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}
