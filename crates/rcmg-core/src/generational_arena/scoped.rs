use super::{GenerationalArena, GenerationalArenaError, GenerationalHandle};

/// 将文档、部件或存储作用域与局部代际句柄组合的身份。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ScopedGenerationalHandle<Scope> {
    scope: Scope,
    local: GenerationalHandle,
}

impl<Scope> ScopedGenerationalHandle<Scope> {
    /// 从持久化作用域 ID 和局部句柄重建完整身份。
    pub const fn new(scope: Scope, local: GenerationalHandle) -> Self {
        Self { scope, local }
    }

    /// 返回作用域 ID。
    pub const fn scope(&self) -> &Scope {
        &self.scope
    }

    /// 返回作用域内的局部代际句柄。
    pub const fn local(&self) -> GenerationalHandle {
        self.local
    }

    /// 将完整身份拆分为作用域和局部句柄。
    pub fn into_parts(self) -> (Scope, GenerationalHandle) {
        (self.scope, self.local)
    }
}

/// 由调用方稳定作用域 ID 隔离的代际 Arena。
///
/// `Scope` 应使用文档、部件定义或持久存储的稳定 ID。即使两个 Arena 的局部槽和代际
/// 完全相同，作用域不同时也不会访问到对象。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopedGenerationalArena<Scope, T> {
    scope: Scope,
    local: GenerationalArena<T>,
}

impl<Scope: Clone + Eq, T> ScopedGenerationalArena<Scope, T> {
    /// 使用稳定作用域 ID 创建空 Arena。
    pub const fn new(scope: Scope) -> Self {
        Self {
            scope,
            local: GenerationalArena::new(),
        }
    }

    /// 使用稳定作用域 ID 和预留槽容量创建 Arena。
    pub fn with_capacity(scope: Scope, capacity: usize) -> Self {
        Self {
            scope,
            local: GenerationalArena::with_capacity(capacity),
        }
    }

    /// 返回作用域 ID。
    pub const fn scope(&self) -> &Scope {
        &self.scope
    }

    /// 插入对象并返回作用域完整身份。
    pub fn insert(
        &mut self,
        value: T,
    ) -> Result<ScopedGenerationalHandle<Scope>, GenerationalArenaError> {
        let local = self.local.insert(value)?;
        Ok(ScopedGenerationalHandle::new(self.scope.clone(), local))
    }

    /// 返回活动元素数量。
    pub const fn len(&self) -> usize {
        self.local.len()
    }

    /// 返回是否没有活动元素。
    pub const fn is_empty(&self) -> bool {
        self.local.is_empty()
    }

    /// 返回已分配槽数量。
    pub fn slot_count(&self) -> usize {
        self.local.slot_count()
    }

    /// 判断完整身份是否属于当前作用域且仍有效。
    pub fn contains(&self, handle: &ScopedGenerationalHandle<Scope>) -> bool {
        self.matches_scope(handle) && self.local.contains(handle.local)
    }

    /// 获取只读对象；作用域不匹配时返回 `None`。
    pub fn get(&self, handle: &ScopedGenerationalHandle<Scope>) -> Option<&T> {
        self.matches_scope(handle)
            .then(|| self.local.get(handle.local))
            .flatten()
    }

    /// 获取可变对象；作用域不匹配时返回 `None`。
    pub fn get_mut(&mut self, handle: &ScopedGenerationalHandle<Scope>) -> Option<&mut T> {
        if handle.scope != self.scope {
            return None;
        }
        self.local.get_mut(handle.local)
    }

    /// 同时借用两个不同且属于当前作用域的对象。
    pub fn get2_mut(
        &mut self,
        first: &ScopedGenerationalHandle<Scope>,
        second: &ScopedGenerationalHandle<Scope>,
    ) -> Option<(&mut T, &mut T)> {
        if first.scope != self.scope || second.scope != self.scope {
            return None;
        }
        self.local.get2_mut(first.local, second.local)
    }

    /// 删除完整身份指向的对象。
    pub fn remove(&mut self, handle: &ScopedGenerationalHandle<Scope>) -> Option<T> {
        if handle.scope != self.scope {
            return None;
        }
        self.local.remove(handle.local)
    }

    /// 以局部槽索引升序枚举完整身份和值。
    pub fn iter(&self) -> impl Iterator<Item = (ScopedGenerationalHandle<Scope>, &T)> {
        self.local.iter().map(|(local, value)| {
            (
                ScopedGenerationalHandle::new(self.scope.clone(), local),
                value,
            )
        })
    }

    /// 以局部槽索引升序枚举完整身份和可变值。
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (ScopedGenerationalHandle<Scope>, &mut T)> {
        let scope = self.scope.clone();
        self.local
            .iter_mut()
            .map(move |(local, value)| (ScopedGenerationalHandle::new(scope.clone(), local), value))
    }

    /// 清除全部对象并使当前作用域中的所有既有句柄失效。
    pub fn clear(&mut self) {
        self.local.clear();
    }

    fn matches_scope(&self, handle: &ScopedGenerationalHandle<Scope>) -> bool {
        handle.scope == self.scope
    }
}
