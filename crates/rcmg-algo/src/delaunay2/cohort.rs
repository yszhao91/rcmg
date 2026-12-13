//! 常见单来源无堆分配；重复位置使用有序集，避免逆序重复输入的平方级移动。
use alloc::collections::{BTreeSet, btree_set};

#[derive(Clone, Debug)]
pub(super) enum Cohort {
    One(u64),
    Many(BTreeSet<u64>),
}
impl Cohort {
    pub fn len(&self) -> usize {
        match self {
            Self::One(_) => 1,
            Self::Many(ids) => ids.len(),
        }
    }
    pub fn first(&self) -> u64 {
        match self {
            Self::One(id) => *id,
            Self::Many(ids) => *ids.first().expect("cohort非空"),
        }
    }
    pub fn contains(&self, id: u64) -> bool {
        match self {
            Self::One(old) => id == *old,
            Self::Many(ids) => ids.contains(&id),
        }
    }
    pub fn insert(&mut self, id: u64) {
        match self {
            Self::One(old) if *old != id => *self = Self::Many([*old, id].into_iter().collect()),
            Self::Many(ids) => {
                ids.insert(id);
            }
            _ => {}
        }
    }
    pub fn remove_shared(&mut self, id: u64) {
        if let Self::Many(ids) = self {
            ids.remove(&id);
            if ids.len() == 1 {
                *self = Self::One(*ids.first().expect("剩余单来源"));
            }
        }
    }
    pub fn iter(&self) -> Ids<'_> {
        match self {
            Self::One(id) => Ids::One(Some(*id)),
            Self::Many(ids) => Ids::Many(ids.iter()),
        }
    }
}
pub(super) enum Ids<'a> {
    One(Option<u64>),
    Many(btree_set::Iter<'a, u64>),
}
impl Iterator for Ids<'_> {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        match self {
            Self::One(id) => id.take(),
            Self::Many(ids) => ids.next().copied(),
        }
    }
}
