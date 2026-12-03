use alloc::{vec, vec::Vec};

use super::DisjointSetError;

/// 使用路径压缩和按大小合并的紧凑并查集。
///
/// 适合只增加连通关系的拓扑分组、约束岛和候选聚类。删除边或事务回滚应使用
/// [`super::RollbackDisjointSet`] 或更高层动态连通结构。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DisjointSet {
    parent: Vec<usize>,
    size: Vec<usize>,
    components: usize,
}

impl DisjointSet {
    /// 创建空结构。
    pub const fn new() -> Self {
        Self {
            parent: Vec::new(),
            size: Vec::new(),
            components: 0,
        }
    }

    /// 创建包含 `len` 个独立分量的结构。
    pub fn with_len(len: usize) -> Self {
        Self {
            parent: (0..len).collect(),
            size: vec![1; len],
            components: len,
        }
    }

    /// 插入一个独立元素并返回其紧凑索引。
    pub fn insert(&mut self) -> usize {
        let index = self.parent.len();
        self.parent.push(index);
        self.size.push(1);
        self.components += 1;
        index
    }

    /// 返回元素数量。
    pub fn len(&self) -> usize {
        self.parent.len()
    }

    /// 返回结构是否为空。
    pub fn is_empty(&self) -> bool {
        self.parent.is_empty()
    }

    /// 返回当前连通分量数量。
    pub fn component_count(&self) -> usize {
        self.components
    }

    /// 查询根并压缩访问路径。
    pub fn find(&mut self, index: usize) -> Result<usize, DisjointSetError> {
        self.validate(index)?;
        let mut root = index;
        while self.parent[root] != root {
            root = self.parent[root];
        }
        let mut cursor = index;
        while self.parent[cursor] != cursor {
            let next = self.parent[cursor];
            self.parent[cursor] = root;
            cursor = next;
        }
        Ok(root)
    }

    /// 只读查询根，不执行路径压缩。
    pub fn find_readonly(&self, index: usize) -> Result<usize, DisjointSetError> {
        self.validate(index)?;
        let mut root = index;
        while self.parent[root] != root {
            root = self.parent[root];
        }
        Ok(root)
    }

    /// 合并两个分量；已经连通时返回 `false`。
    pub fn union(&mut self, left: usize, right: usize) -> Result<bool, DisjointSetError> {
        let mut left_root = self.find(left)?;
        let mut right_root = self.find(right)?;
        if left_root == right_root {
            return Ok(false);
        }
        if self.size[left_root] < self.size[right_root] {
            core::mem::swap(&mut left_root, &mut right_root);
        }
        self.parent[right_root] = left_root;
        self.size[left_root] += self.size[right_root];
        self.components -= 1;
        Ok(true)
    }

    /// 判断两个元素是否连通。
    pub fn connected(&mut self, left: usize, right: usize) -> Result<bool, DisjointSetError> {
        Ok(self.find(left)? == self.find(right)?)
    }

    /// 返回指定元素所属分量的元素数量。
    pub fn component_size(&mut self, index: usize) -> Result<usize, DisjointSetError> {
        let root = self.find(index)?;
        Ok(self.size[root])
    }

    fn validate(&self, index: usize) -> Result<(), DisjointSetError> {
        if index < self.parent.len() {
            Ok(())
        } else {
            Err(DisjointSetError::IndexOutOfBounds {
                index,
                len: self.parent.len(),
            })
        }
    }
}
