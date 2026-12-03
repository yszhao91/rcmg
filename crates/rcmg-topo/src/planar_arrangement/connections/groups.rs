//! 只合并获证事件/端点等价；坐标相等本身不触发union。
use super::PlanarConnectionError as Error;
use alloc::vec::Vec;
use rcmg_core::disjoint_set::DisjointSet;
use rcmg_scalar::Interval64;
pub(super) struct Group<K> {
    pub point: [f32; 2],
    pub bounds: [Interval64; 2],
    key: Option<K>,
}
pub(super) struct Groups<K> {
    pub rows: Vec<Group<K>>,
    sets: DisjointSet,
    capacity: usize,
}
impl<K: Clone + Ord> Groups<K> {
    pub fn new(capacity: usize) -> Self {
        Self {
            rows: Vec::new(),
            sets: DisjointSet::new(),
            capacity,
        }
    }
    pub fn push(
        &mut self,
        point: [f32; 2],
        bounds: [Interval64; 2],
        key: Option<K>,
    ) -> Result<usize, Error> {
        if self.rows.len() >= self.capacity {
            return Err(Error::Uncertified);
        }
        let index = self.sets.insert();
        self.rows.push(Group { point, bounds, key });
        Ok(index)
    }
    pub fn root(&mut self, at: usize) -> Result<usize, Error> {
        self.sets.find(at).map_err(|_| Error::Uncertified)
    }
    pub fn join(&mut self, a: usize, b: usize) -> Result<(), Error> {
        let a = self.root(a)?;
        let b = self.root(b)?;
        if a == b {
            return Ok(());
        }
        if self.rows[a].point != self.rows[b].point
            || matches!((&self.rows[a].key, &self.rows[b].key), (Some(a), Some(b)) if a != b)
        {
            return Err(Error::Uncertified);
        }
        let bounds = [
            self.rows[a].bounds[0]
                .intersection(self.rows[b].bounds[0])
                .ok_or(Error::Uncertified)?,
            self.rows[a].bounds[1]
                .intersection(self.rows[b].bounds[1])
                .ok_or(Error::Uncertified)?,
        ];
        // 公共DSU决定结构root，身份端决定规范数据；不能让新event吞掉旧Key的UV位型。
        let preferred = if self.rows[a].key.is_some() {
            a
        } else if self.rows[b].key.is_some() {
            b
        } else {
            a
        };
        let point = self.rows[preferred].point;
        let key = self.rows[preferred].key.take();
        self.sets.union(a, b).map_err(|_| Error::Uncertified)?;
        let root = self.root(a)?;
        self.rows[root].point = point;
        self.rows[root].bounds = bounds;
        self.rows[root].key = key;
        Ok(())
    }
}
