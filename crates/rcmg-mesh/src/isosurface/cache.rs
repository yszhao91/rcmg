//! 两层缓存复用相邻单元交点；内存为 O(nx*ny)，不随深度增长。
use super::IsosurfaceError;
use alloc::vec::Vec;

pub(super) struct EdgeCache {
    entries: Vec<usize>,
    width: usize,
    plane: usize,
}
impl EdgeCache {
    pub(super) fn new(width: usize, height: usize) -> Result<Self, IsosurfaceError> {
        let plane = width.checked_mul(height).ok_or(IsosurfaceError::Capacity)?;
        let count = plane.checked_mul(8).ok_or(IsosurfaceError::Capacity)?;
        let mut entries = Vec::new();
        entries
            .try_reserve_exact(count)
            .map_err(|_| IsosurfaceError::Allocation)?;
        entries.resize(count, usize::MAX);
        Ok(Self {
            entries,
            width,
            plane,
        })
    }
    pub(super) fn advance(&mut self, z: usize) {
        // 保留当前层的 x/y 边和等值端点，复用退役层存放下一层。
        let top = ((z + 1) % 2) * 4 * self.plane;
        self.entries[top..top + 4 * self.plane].fill(usize::MAX);
        let vertical = (z % 2 * 4 + 2) * self.plane;
        self.entries[vertical..vertical + self.plane].fill(usize::MAX);
    }
    pub(super) fn slot(&self, position: [usize; 3], kind: usize) -> usize {
        (position[2] % 2 * 4 + kind) * self.plane + position[1] * self.width + position[0]
    }
    pub(super) fn get(&self, slot: usize) -> Option<usize> {
        (self.entries[slot] != usize::MAX).then_some(self.entries[slot])
    }
    pub(super) fn set(&mut self, slot: usize, vertex: usize) {
        self.entries[slot] = vertex;
    }
}
