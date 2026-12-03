use super::tree::{Node, SparseVoxelOctree, SparseVoxelOctreeError, VoxelOctreeCoordinate};

/// 体素坐标中的半开区域 `[min, max_exclusive)`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoxelOctreeBounds {
    min: VoxelOctreeCoordinate,
    max_exclusive: VoxelOctreeCoordinate,
}

impl VoxelOctreeBounds {
    pub fn new(
        min: VoxelOctreeCoordinate,
        max_exclusive: VoxelOctreeCoordinate,
    ) -> Result<Self, SparseVoxelOctreeError> {
        if min.x >= max_exclusive.x || min.y >= max_exclusive.y || min.z >= max_exclusive.z {
            return Err(SparseVoxelOctreeError::EmptyBounds);
        }
        Ok(Self { min, max_exclusive })
    }

    pub const fn min(self) -> VoxelOctreeCoordinate {
        self.min
    }

    pub const fn max_exclusive(self) -> VoxelOctreeCoordinate {
        self.max_exclusive
    }

    fn contains(self, coordinate: VoxelOctreeCoordinate) -> bool {
        coordinate.x >= self.min.x
            && coordinate.y >= self.min.y
            && coordinate.z >= self.min.z
            && coordinate.x < self.max_exclusive.x
            && coordinate.y < self.max_exclusive.y
            && coordinate.z < self.max_exclusive.z
    }
}

impl<T> SparseVoxelOctree<T> {
    /// 层级剪枝遍历区域中的叶体素。
    pub fn visit_region(
        &self,
        bounds: VoxelOctreeBounds,
        mut visitor: impl FnMut(VoxelOctreeCoordinate, &T),
    ) -> Result<(), SparseVoxelOctreeError> {
        if bounds.max_exclusive.x > self.extent
            || bounds.max_exclusive.y > self.extent
            || bounds.max_exclusive.z > self.extent
        {
            return Err(SparseVoxelOctreeError::BoundsOutOfRange);
        }
        if let Some(root) = self.root.as_deref() {
            visit_region_node(
                root,
                self.depth,
                VoxelOctreeCoordinate::new(0, 0, 0),
                bounds,
                &mut visitor,
            );
        }
        Ok(())
    }

    /// 使用同一剪枝路径统计区域叶数量。
    pub fn count_region(&self, bounds: VoxelOctreeBounds) -> Result<usize, SparseVoxelOctreeError> {
        let mut count = 0;
        self.visit_region(bounds, |_, _| count += 1)?;
        Ok(count)
    }
}

fn visit_region_node<T>(
    node: &Node<T>,
    level: u8,
    origin: VoxelOctreeCoordinate,
    bounds: VoxelOctreeBounds,
    visitor: &mut impl FnMut(VoxelOctreeCoordinate, &T),
) {
    if !node_intersects(origin, level, bounds) {
        return;
    }
    match node {
        Node::Leaf(value) => {
            if bounds.contains(origin) {
                visitor(origin, value);
            }
        }
        Node::Branch { children } => {
            let bit = level - 1;
            for (index, child) in children.iter().enumerate() {
                let Some(child) = child.as_deref() else {
                    continue;
                };
                let child_origin = VoxelOctreeCoordinate::new(
                    origin.x | (((index & 1) as u32) << bit),
                    origin.y | ((((index >> 1) & 1) as u32) << bit),
                    origin.z | ((((index >> 2) & 1) as u32) << bit),
                );
                visit_region_node(child, level - 1, child_origin, bounds, visitor);
            }
        }
    }
}

fn node_intersects(origin: VoxelOctreeCoordinate, level: u8, bounds: VoxelOctreeBounds) -> bool {
    let extent = 1_u32 << level;
    origin.x < bounds.max_exclusive.x
        && origin.y < bounds.max_exclusive.y
        && origin.z < bounds.max_exclusive.z
        && origin.x + extent > bounds.min.x
        && origin.y + extent > bounds.min.y
        && origin.z + extent > bounds.min.z
}
