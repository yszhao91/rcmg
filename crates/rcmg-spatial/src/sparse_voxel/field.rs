use alloc::{collections::BTreeMap, vec::Vec};

/// 整数体素坐标。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VoxelCoordinate {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl VoxelCoordinate {
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }
}

/// brick 的整数坐标。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VoxelBrickCoordinate {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

/// 稀疏体素结构错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SparseVoxelError {
    ZeroBrickSide,
    BrickVolumeOverflow,
}

#[derive(Debug)]
struct VoxelBrick<T> {
    values: Vec<Option<T>>,
    active: usize,
}

impl<T> VoxelBrick<T> {
    fn new(volume: usize) -> Self {
        Self {
            values: core::iter::repeat_with(|| None).take(volume).collect(),
            active: 0,
        }
    }

    fn insert(&mut self, index: usize, value: T) -> Option<T> {
        let previous = self.values[index].replace(value);
        if previous.is_none() {
            self.active += 1;
        }
        previous
    }

    fn remove(&mut self, index: usize) -> Option<T> {
        let previous = self.values[index].take();
        if previous.is_some() {
            self.active -= 1;
        }
        previous
    }
}

/// 只为活动体素分配固定尺寸 brick 的通用稀疏体场。
#[derive(Debug)]
pub struct SparseVoxelField<T> {
    brick_side: u16,
    brick_volume: usize,
    active_voxels: usize,
    bricks: BTreeMap<VoxelBrickCoordinate, VoxelBrick<T>>,
}

impl<T> SparseVoxelField<T> {
    pub fn new(brick_side: u16) -> Result<Self, SparseVoxelError> {
        if brick_side == 0 {
            return Err(SparseVoxelError::ZeroBrickSide);
        }
        let side = usize::from(brick_side);
        let brick_volume = side
            .checked_mul(side)
            .and_then(|area| area.checked_mul(side))
            .ok_or(SparseVoxelError::BrickVolumeOverflow)?;
        Ok(Self {
            brick_side,
            brick_volume,
            active_voxels: 0,
            bricks: BTreeMap::new(),
        })
    }

    pub const fn brick_side(&self) -> u16 {
        self.brick_side
    }

    pub fn brick_count(&self) -> usize {
        self.bricks.len()
    }

    pub const fn active_voxel_count(&self) -> usize {
        self.active_voxels
    }

    pub const fn is_empty(&self) -> bool {
        self.active_voxels == 0
    }

    /// 插入活动体素并返回旧值。
    pub fn insert(&mut self, coordinate: VoxelCoordinate, value: T) -> Option<T> {
        let (brick, index) = self.address(coordinate);
        let previous = self
            .bricks
            .entry(brick)
            .or_insert_with(|| VoxelBrick::new(self.brick_volume))
            .insert(index, value);
        if previous.is_none() {
            self.active_voxels += 1;
        }
        previous
    }

    /// 移除体素；最后一个活动值移除后自动释放 brick。
    pub fn remove(&mut self, coordinate: VoxelCoordinate) -> Option<T> {
        let (brick, index) = self.address(coordinate);
        let (previous, empty) = {
            let block = self.bricks.get_mut(&brick)?;
            let previous = block.remove(index);
            (previous, block.active == 0)
        };
        if previous.is_some() {
            self.active_voxels -= 1;
        }
        if empty {
            self.bricks.remove(&brick);
        }
        previous
    }

    pub fn get(&self, coordinate: VoxelCoordinate) -> Option<&T> {
        let (brick, index) = self.address(coordinate);
        self.bricks.get(&brick)?.values[index].as_ref()
    }

    pub fn contains(&self, coordinate: VoxelCoordinate) -> bool {
        self.get(coordinate).is_some()
    }

    /// 以稳定坐标顺序遍历全部活动体素。
    pub fn iter(&self) -> impl Iterator<Item = (VoxelCoordinate, &T)> {
        let side = i32::from(self.brick_side);
        self.bricks.iter().flat_map(move |(brick, block)| {
            block
                .values
                .iter()
                .enumerate()
                .filter_map(move |(index, value)| {
                    let value = value.as_ref()?;
                    let side_usize = side as usize;
                    let x = index % side_usize;
                    let yz = index / side_usize;
                    let y = yz % side_usize;
                    let z = yz / side_usize;
                    Some((
                        VoxelCoordinate::new(
                            global_axis(brick.x, side, x),
                            global_axis(brick.y, side, y),
                            global_axis(brick.z, side, z),
                        ),
                        value,
                    ))
                })
        })
    }

    fn address(&self, coordinate: VoxelCoordinate) -> (VoxelBrickCoordinate, usize) {
        let side = i32::from(self.brick_side);
        let brick = VoxelBrickCoordinate {
            x: coordinate.x.div_euclid(side),
            y: coordinate.y.div_euclid(side),
            z: coordinate.z.div_euclid(side),
        };
        let local_x = coordinate.x.rem_euclid(side) as usize;
        let local_y = coordinate.y.rem_euclid(side) as usize;
        let local_z = coordinate.z.rem_euclid(side) as usize;
        let side = side as usize;
        (brick, (local_z * side + local_y) * side + local_x)
    }
}

fn global_axis(brick: i32, side: i32, local: usize) -> i32 {
    let value = i64::from(brick) * i64::from(side) + local as i64;
    debug_assert!(i32::try_from(value).is_ok());
    value as i32
}
