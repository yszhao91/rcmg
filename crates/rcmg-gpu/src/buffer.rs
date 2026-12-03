//! GPU 缓冲区管理

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

/// GPU 缓冲区类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferType {
    /// 存储缓冲区（可读写）
    Storage,
    /// 统一缓冲区（只读）
    Uniform,
    /// 顶点缓冲区
    Vertex,
    /// 索引缓冲区
    Index,
}

/// GPU 缓冲区使用标志
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BufferUsage {
    /// 可从 CPU 复制到 GPU
    pub copy_dst: bool,
    /// 可从 GPU 复制到 CPU
    pub copy_src: bool,
    /// 可用于存储（计算着色器读写）
    pub storage: bool,
    /// 可用于统一缓冲区（只读）
    pub uniform: bool,
}

impl BufferUsage {
    /// 创建存储缓冲区使用标志
    pub const fn storage() -> Self {
        Self {
            copy_dst: true,
            copy_src: true,
            storage: true,
            uniform: false,
        }
    }

    /// 创建统一缓冲区使用标志
    pub const fn uniform() -> Self {
        Self {
            copy_dst: true,
            copy_src: false,
            storage: false,
            uniform: true,
        }
    }
}

/// GPU 缓冲区描述符
#[derive(Debug, Clone)]
pub struct BufferDescriptor {
    /// 缓冲区大小（字节）
    pub size: usize,
    /// 缓冲区类型
    pub buffer_type: BufferType,
    /// 使用标志
    pub usage: BufferUsage,
}

/// GPU 缓冲区句柄
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BufferHandle(pub usize);

/// GPU 缓冲区管理器
pub struct BufferManager {
    /// 已分配的缓冲区
    buffers: Vec<BufferDescriptor>,
    /// 下一个缓冲区 ID
    next_id: usize,
}

impl BufferManager {
    /// 创建新的缓冲区管理器
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_gpu::buffer::{BufferManager, BufferDescriptor, BufferType, BufferUsage};
    ///
    /// let mut manager = BufferManager::new();
    ///
    /// let desc = BufferDescriptor {
    ///     size: 1024,
    ///     buffer_type: BufferType::Storage,
    ///     usage: BufferUsage::storage(),
    /// };
    ///
    /// let handle = manager.create_buffer(desc);
    /// ```
    pub fn new() -> Self {
        Self {
            buffers: Vec::new(),
            next_id: 0,
        }
    }

    /// 创建缓冲区
    ///
    /// # 参数
    /// - `desc`: 缓冲区描述符
    ///
    /// # 返回
    /// 缓冲区句柄
    pub fn create_buffer(&mut self, desc: BufferDescriptor) -> BufferHandle {
        let id = self.next_id;
        self.next_id += 1;
        self.buffers.push(desc);
        BufferHandle(id)
    }

    /// 销毁缓冲区
    pub fn destroy_buffer(&mut self, handle: BufferHandle) {
        if handle.0 < self.buffers.len() {
            // 简化实现：不实际删除，只标记为无效
            // 实际实现应该释放 GPU 内存
        }
    }

    /// 获取缓冲区描述符
    pub fn get_buffer_descriptor(&self, handle: BufferHandle) -> Option<&BufferDescriptor> {
        self.buffers.get(handle.0)
    }

    /// 获取已分配缓冲区数量
    pub fn buffer_count(&self) -> usize {
        self.buffers.len()
    }

    /// 获取总分配大小（字节）
    pub fn total_allocated_size(&self) -> usize {
        self.buffers.iter().map(|b| b.size).sum()
    }
}

impl Default for BufferManager {
    fn default() -> Self {
        Self::new()
    }
}

/// 缓冲区池（用于减少分配开销）
pub struct BufferPool {
    /// 缓冲区管理器
    manager: BufferManager,
    /// 空闲缓冲区（按大小分组）
    free_buffers: Vec<(usize, BufferHandle)>,
}

impl BufferPool {
    /// 创建新的缓冲区池
    pub fn new() -> Self {
        Self {
            manager: BufferManager::new(),
            free_buffers: Vec::new(),
        }
    }

    /// 分配缓冲区（优先复用）
    ///
    /// # 参数
    /// - `size`: 缓冲区大小
    /// - `buffer_type`: 缓冲区类型
    /// - `usage`: 使用标志
    ///
    /// # 返回
    /// 缓冲区句柄
    pub fn allocate(
        &mut self,
        size: usize,
        buffer_type: BufferType,
        usage: BufferUsage,
    ) -> BufferHandle {
        // 查找合适的空闲缓冲区
        if let Some(pos) = self.free_buffers.iter().position(|(s, _)| *s >= size) {
            let (_, handle) = self.free_buffers.remove(pos);
            return handle;
        }

        // 没有合适的空闲缓冲区，创建新的
        let desc = BufferDescriptor {
            size,
            buffer_type,
            usage,
        };
        self.manager.create_buffer(desc)
    }

    /// 释放缓冲区（放回池中）
    pub fn deallocate(&mut self, handle: BufferHandle) {
        if let Some(desc) = self.manager.get_buffer_descriptor(handle) {
            self.free_buffers.push((desc.size, handle));
        }
    }

    /// 清空池（销毁所有缓冲区）
    pub fn clear(&mut self) {
        for (_, handle) in self.free_buffers.drain(..) {
            self.manager.destroy_buffer(handle);
        }
    }

    /// 获取池统计信息
    pub fn stats(&self) -> BufferPoolStats {
        BufferPoolStats {
            total_buffers: self.manager.buffer_count(),
            free_buffers: self.free_buffers.len(),
            total_size: self.manager.total_allocated_size(),
        }
    }
}

impl Default for BufferPool {
    fn default() -> Self {
        Self::new()
    }
}

/// 缓冲区池统计信息
#[derive(Debug, Clone, Copy)]
pub struct BufferPoolStats {
    /// 总缓冲区数
    pub total_buffers: usize,
    /// 空闲缓冲区数
    pub free_buffers: usize,
    /// 总分配大小（字节）
    pub total_size: usize,
}

#[cfg(test)]
mod tests {
    use super::{BufferDescriptor, BufferManager, BufferPool, BufferType, BufferUsage};

    #[test]
    fn test_buffer_manager() {
        let mut manager = BufferManager::new();

        let desc = BufferDescriptor {
            size: 1024,
            buffer_type: BufferType::Storage,
            usage: BufferUsage::storage(),
        };

        let handle = manager.create_buffer(desc.clone());
        assert_eq!(manager.buffer_count(), 1);

        let retrieved = manager.get_buffer_descriptor(handle);
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().size, 1024);
    }

    #[test]
    fn test_buffer_pool() {
        let mut pool = BufferPool::new();

        let handle1 = pool.allocate(1024, BufferType::Storage, BufferUsage::storage());
        let _handle2 = pool.allocate(2048, BufferType::Storage, BufferUsage::storage());

        let stats = pool.stats();
        assert_eq!(stats.total_buffers, 2);
        assert_eq!(stats.free_buffers, 0);

        pool.deallocate(handle1);
        let stats = pool.stats();
        assert_eq!(stats.free_buffers, 1);

        // 复用缓冲区
        let _handle3 = pool.allocate(512, BufferType::Storage, BufferUsage::storage());
        let stats = pool.stats();
        assert_eq!(stats.total_buffers, 2); // 没有创建新缓冲区
        assert_eq!(stats.free_buffers, 0);
    }

    #[test]
    fn test_buffer_usage() {
        let storage = BufferUsage::storage();
        assert!(storage.storage);
        assert!(storage.copy_dst);
        assert!(storage.copy_src);

        let uniform = BufferUsage::uniform();
        assert!(uniform.uniform);
        assert!(uniform.copy_dst);
        assert!(!uniform.storage);
    }
}
