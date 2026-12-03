use alloc::vec::Vec;

use super::DisjointSetError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct UnionChange {
    child: usize,
    parent: usize,
    parent_size_before: usize,
    version: u64,
}

/// 可回滚并查集的不可伪造历史检查点。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RollbackSnapshot {
    history_len: usize,
    history_tail_version: u64,
    element_len: usize,
    element_tail_version: u64,
    components: usize,
}

/// 按大小合并但不做路径压缩的可回滚并查集。
///
/// 单次查找为 `O(log n)`，快照为 `O(1)`，回滚与撤销的成功合并数线性相关。
/// 历史版本标记可拒绝“回滚后重新分支”产生的陈旧快照。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RollbackDisjointSet {
    parent: Vec<usize>,
    size: Vec<usize>,
    element_versions: Vec<u64>,
    history: Vec<UnionChange>,
    components: usize,
    next_version: u64,
}

impl RollbackDisjointSet {
    /// 创建空结构。
    pub const fn new() -> Self {
        Self {
            parent: Vec::new(),
            size: Vec::new(),
            element_versions: Vec::new(),
            history: Vec::new(),
            components: 0,
            next_version: 1,
        }
    }

    /// 创建包含 `len` 个独立分量的结构。
    pub fn with_len(len: usize) -> Self {
        let mut result = Self::new();
        for _ in 0..len {
            result.insert();
        }
        result
    }

    /// 插入独立元素并返回紧凑索引。
    pub fn insert(&mut self) -> usize {
        let index = self.parent.len();
        let version = self.take_version();
        self.parent.push(index);
        self.size.push(1);
        self.element_versions.push(version);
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

    /// 创建当前历史前缀的常量时间快照。
    pub fn snapshot(&self) -> RollbackSnapshot {
        RollbackSnapshot {
            history_len: self.history.len(),
            history_tail_version: self.history.last().map_or(0, |change| change.version),
            element_len: self.parent.len(),
            element_tail_version: self.element_versions.last().copied().unwrap_or(0),
            components: self.components,
        }
    }

    /// 回滚到有效祖先快照。
    pub fn rollback(&mut self, snapshot: RollbackSnapshot) -> Result<(), DisjointSetError> {
        if !self.snapshot_is_valid(snapshot) {
            return Err(DisjointSetError::InvalidSnapshot);
        }
        while self.history.len() > snapshot.history_len {
            let change = self.history.pop().expect("长度检查保证存在历史记录");
            self.parent[change.child] = change.child;
            self.size[change.parent] = change.parent_size_before;
        }
        self.parent.truncate(snapshot.element_len);
        self.size.truncate(snapshot.element_len);
        self.element_versions.truncate(snapshot.element_len);
        self.components = snapshot.components;
        Ok(())
    }

    /// 只读查询根。
    pub fn find(&self, index: usize) -> Result<usize, DisjointSetError> {
        self.validate(index)?;
        let mut root = index;
        while self.parent[root] != root {
            root = self.parent[root];
        }
        Ok(root)
    }

    /// 合并两个分量；已经连通时不写入历史并返回 `false`。
    pub fn union(&mut self, left: usize, right: usize) -> Result<bool, DisjointSetError> {
        let mut left_root = self.find(left)?;
        let mut right_root = self.find(right)?;
        if left_root == right_root {
            return Ok(false);
        }
        if self.size[left_root] < self.size[right_root] {
            core::mem::swap(&mut left_root, &mut right_root);
        }
        let change = UnionChange {
            child: right_root,
            parent: left_root,
            parent_size_before: self.size[left_root],
            version: self.take_version(),
        };
        self.parent[right_root] = left_root;
        self.size[left_root] += self.size[right_root];
        self.history.push(change);
        self.components -= 1;
        Ok(true)
    }

    /// 判断两个元素是否连通。
    pub fn connected(&self, left: usize, right: usize) -> Result<bool, DisjointSetError> {
        Ok(self.find(left)? == self.find(right)?)
    }

    /// 返回指定元素所属分量大小。
    pub fn component_size(&self, index: usize) -> Result<usize, DisjointSetError> {
        let root = self.find(index)?;
        Ok(self.size[root])
    }

    fn snapshot_is_valid(&self, snapshot: RollbackSnapshot) -> bool {
        snapshot.history_len <= self.history.len()
            && snapshot.element_len <= self.parent.len()
            && tail_version(&self.history, snapshot.history_len) == snapshot.history_tail_version
            && tail_element_version(&self.element_versions, snapshot.element_len)
                == snapshot.element_tail_version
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

    fn take_version(&mut self) -> u64 {
        let version = self.next_version;
        self.next_version = self.next_version.checked_add(1).unwrap_or(1);
        version
    }
}

fn tail_version(history: &[UnionChange], len: usize) -> u64 {
    len.checked_sub(1)
        .and_then(|index| history.get(index))
        .map_or(0, |change| change.version)
}

fn tail_element_version(versions: &[u64], len: usize) -> u64 {
    len.checked_sub(1)
        .and_then(|index| versions.get(index))
        .copied()
        .unwrap_or(0)
}
