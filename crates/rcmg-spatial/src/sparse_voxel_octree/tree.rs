use alloc::boxed::Box;

/// SVO 根空间内的无符号体素坐标。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VoxelOctreeCoordinate {
    pub x: u32,
    pub y: u32,
    pub z: u32,
}

impl VoxelOctreeCoordinate {
    pub const fn new(x: u32, y: u32, z: u32) -> Self {
        Self { x, y, z }
    }
}

/// SVO 配置或坐标错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SparseVoxelOctreeError {
    ZeroDepth,
    DepthExceeds31,
    CoordinateOutOfBounds {
        coordinate: VoxelOctreeCoordinate,
        extent: u32,
    },
    EmptyBounds,
    BoundsOutOfRange,
}

#[derive(Debug)]
pub(super) enum Node<T> {
    Branch { children: [Option<Box<Node<T>>>; 8] },
    Leaf(T),
}

impl<T> Node<T> {
    fn branch() -> Self {
        Self::Branch {
            children: core::array::from_fn(|_| None),
        }
    }
}

/// 固定叶深度、删除后自动剪枝的 Sparse Voxel Octree。
#[derive(Debug)]
pub struct SparseVoxelOctree<T> {
    pub(super) depth: u8,
    pub(super) extent: u32,
    leaf_count: usize,
    pub(super) root: Option<Box<Node<T>>>,
}

impl<T> SparseVoxelOctree<T> {
    pub fn new(depth: u8) -> Result<Self, SparseVoxelOctreeError> {
        if depth == 0 {
            return Err(SparseVoxelOctreeError::ZeroDepth);
        }
        if depth > 31 {
            return Err(SparseVoxelOctreeError::DepthExceeds31);
        }
        Ok(Self {
            depth,
            extent: 1_u32 << depth,
            leaf_count: 0,
            root: None,
        })
    }

    pub const fn depth(&self) -> u8 {
        self.depth
    }

    pub const fn extent(&self) -> u32 {
        self.extent
    }

    pub const fn leaf_count(&self) -> usize {
        self.leaf_count
    }

    pub const fn is_empty(&self) -> bool {
        self.leaf_count == 0
    }

    /// 插入叶体素并返回同坐标旧值。
    pub fn insert(
        &mut self,
        coordinate: VoxelOctreeCoordinate,
        value: T,
    ) -> Result<Option<T>, SparseVoxelOctreeError> {
        self.validate_coordinate(coordinate)?;
        let previous = insert_node(&mut self.root, self.depth, coordinate, value);
        if previous.is_none() {
            self.leaf_count += 1;
        }
        Ok(previous)
    }

    pub fn get(
        &self,
        coordinate: VoxelOctreeCoordinate,
    ) -> Result<Option<&T>, SparseVoxelOctreeError> {
        self.validate_coordinate(coordinate)?;
        Ok(get_node(self.root.as_deref(), self.depth, coordinate))
    }

    pub fn contains(
        &self,
        coordinate: VoxelOctreeCoordinate,
    ) -> Result<bool, SparseVoxelOctreeError> {
        self.get(coordinate).map(|value| value.is_some())
    }

    /// 删除叶体素，并递归释放空分支。
    pub fn remove(
        &mut self,
        coordinate: VoxelOctreeCoordinate,
    ) -> Result<Option<T>, SparseVoxelOctreeError> {
        self.validate_coordinate(coordinate)?;
        let removed = remove_node(&mut self.root, self.depth, coordinate);
        if removed.is_some() {
            self.leaf_count -= 1;
        }
        Ok(removed)
    }

    /// 按八叉子节点顺序稳定遍历全部叶体素。
    pub fn visit(&self, mut visitor: impl FnMut(VoxelOctreeCoordinate, &T)) {
        if let Some(root) = self.root.as_deref() {
            visit_node(
                root,
                self.depth,
                VoxelOctreeCoordinate::new(0, 0, 0),
                &mut visitor,
            );
        }
    }

    fn validate_coordinate(
        &self,
        coordinate: VoxelOctreeCoordinate,
    ) -> Result<(), SparseVoxelOctreeError> {
        if coordinate.x >= self.extent || coordinate.y >= self.extent || coordinate.z >= self.extent
        {
            return Err(SparseVoxelOctreeError::CoordinateOutOfBounds {
                coordinate,
                extent: self.extent,
            });
        }
        Ok(())
    }
}

fn insert_node<T>(
    slot: &mut Option<Box<Node<T>>>,
    level: u8,
    coordinate: VoxelOctreeCoordinate,
    value: T,
) -> Option<T> {
    if level == 0 {
        return match slot.replace(Box::new(Node::Leaf(value))).map(|node| *node) {
            Some(Node::Leaf(previous)) => Some(previous),
            Some(Node::Branch { .. }) | None => None,
        };
    }
    if slot.is_none() {
        *slot = Some(Box::new(Node::branch()));
    }
    let Node::Branch { children } = slot.as_deref_mut()? else {
        return None;
    };
    let child = child_index(coordinate, level - 1);
    insert_node(&mut children[child], level - 1, coordinate, value)
}

fn get_node<T>(node: Option<&Node<T>>, level: u8, coordinate: VoxelOctreeCoordinate) -> Option<&T> {
    match (node?, level) {
        (Node::Leaf(value), 0) => Some(value),
        (Node::Branch { children }, level) if level > 0 => get_node(
            children[child_index(coordinate, level - 1)].as_deref(),
            level - 1,
            coordinate,
        ),
        _ => None,
    }
}

fn remove_node<T>(
    slot: &mut Option<Box<Node<T>>>,
    level: u8,
    coordinate: VoxelOctreeCoordinate,
) -> Option<T> {
    if level == 0 {
        return match slot.take().map(|node| *node) {
            Some(Node::Leaf(value)) => Some(value),
            Some(branch @ Node::Branch { .. }) => {
                *slot = Some(Box::new(branch));
                None
            }
            None => None,
        };
    }
    let Node::Branch { children } = slot.as_deref_mut()? else {
        return None;
    };
    let child = child_index(coordinate, level - 1);
    let removed = remove_node(&mut children[child], level - 1, coordinate);
    let empty = children.iter().all(Option::is_none);
    if empty {
        *slot = None;
    }
    removed
}

fn visit_node<T>(
    node: &Node<T>,
    level: u8,
    origin: VoxelOctreeCoordinate,
    visitor: &mut impl FnMut(VoxelOctreeCoordinate, &T),
) {
    match node {
        Node::Leaf(value) => visitor(origin, value),
        Node::Branch { children } => {
            let bit = level - 1;
            for (index, child) in children.iter().enumerate() {
                let Some(child) = child.as_deref() else {
                    continue;
                };
                let coordinate = VoxelOctreeCoordinate::new(
                    origin.x | (((index & 1) as u32) << bit),
                    origin.y | ((((index >> 1) & 1) as u32) << bit),
                    origin.z | ((((index >> 2) & 1) as u32) << bit),
                );
                visit_node(child, level - 1, coordinate, visitor);
            }
        }
    }
}

fn child_index(coordinate: VoxelOctreeCoordinate, bit: u8) -> usize {
    (((coordinate.x >> bit) & 1)
        | (((coordinate.y >> bit) & 1) << 1)
        | (((coordinate.z >> bit) & 1) << 2)) as usize
}
