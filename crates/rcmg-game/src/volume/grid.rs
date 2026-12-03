//! 游戏体素载荷；格点外采用零延拓，采样不夹持边界或负坐标外推。
use std::vec::Vec;

/// 网格尺寸、分配及采样失败，不将错误伪装为空密度。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoxelGridError {
    /// 尺寸乘积溢出。
    DimensionOverflow,
    /// 采样点数量超出调用方额度或 Vec 地址空间。
    Capacity,
    /// 载荷分配失败。
    Allocation,
    /// 公共字段被改成与载荷长度不一致。
    InvalidStorage,
    /// 采样坐标不是有限值。
    NonFiniteCoordinate,
    /// 实际参与插值的载荷不是有限值，或结果无法表示。
    NonFiniteValue,
}

/// 体素格点，x 最快随后 y/z；位置参数使用格点索引单位。
pub struct VoxelGrid {
    pub width: usize,
    pub height: usize,
    pub depth: usize,
    pub data: Vec<f32>,
}

impl VoxelGrid {
    /// 创建零场。需要控制资源额度或处理错误时使用 [`Self::try_new`]。
    /// # Panics
    /// 尺寸溢出、地址空间不足或分配失败时明确 panic。
    pub fn new(width: usize, height: usize, depth: usize) -> Self {
        Self::try_new(width, height, depth, usize::MAX)
            .expect("体素网格创建失败；可失败输入请使用 try_new")
    }

    /// 在 max_values 个 f32 采样点额度内创建零场；零维度允许表示空场。
    pub fn try_new(
        width: usize,
        height: usize,
        depth: usize,
        max_values: usize,
    ) -> Result<Self, VoxelGridError> {
        let count = value_count(width, height, depth)?;
        if count > max_values || count > isize::MAX as usize / core::mem::size_of::<f32>() {
            return Err(VoxelGridError::Capacity);
        }
        let mut data = Vec::new();
        data.try_reserve_exact(count)
            .map_err(|_| VoxelGridError::Allocation)?;
        data.resize(count, 0.0);
        Ok(Self {
            width,
            height,
            depth,
            data,
        })
    }

    /// 越界格点返回零；公共字段被破坏时明确 panic，保持已有零延拓策略。
    pub fn get(&self, x: usize, y: usize, z: usize) -> f32 {
        self.validate_storage().expect("体素载荷与尺寸不一致");
        if x >= self.width || y >= self.height || z >= self.depth {
            return 0.0;
        }
        self.data[(z * self.height + y) * self.width + x]
    }

    /// 越界写入保持原有无操作语义；载荷尺寸不一致时明确 panic。
    pub fn set(&mut self, x: usize, y: usize, z: usize, value: f32) {
        self.validate_storage().expect("体素载荷与尺寸不一致");
        if x < self.width && y < self.height && z < self.depth {
            self.data[(z * self.height + y) * self.width + x] = value;
        }
    }

    /// 零延拓的三线性采样，包括负坐标和边界外一个格距内的过渡。
    /// # Panics
    /// 非有限坐标、参与插值的非有限值或无效载荷时 panic；可失败路径用 try_sample。
    pub fn sample(&self, x: f32, y: f32, z: f32) -> f32 {
        self.try_sample(x, y, z)
            .expect("体素采样失败；可失败输入请使用 try_sample")
    }

    /// 空场返回零；只检查实际参与插值的八个格点，不扫描完整体素数组。
    pub fn try_sample(&self, x: f32, y: f32, z: f32) -> Result<f32, VoxelGridError> {
        self.validate_storage()?;
        let position = [x, y, z].map(f64::from);
        if position.iter().any(|v| !v.is_finite()) {
            return Err(VoxelGridError::NonFiniteCoordinate);
        }
        let dimensions = [self.width, self.height, self.depth];
        if self.data.is_empty()
            || (0..3).any(|i| position[i] <= -1.0 || position[i] >= dimensions[i] as f64)
        {
            return Ok(0.0);
        }
        let base = position.map(f64::floor);
        let fraction: [f64; 3] = core::array::from_fn(|i| position[i] - base[i]);
        let mut sum = 0.0;
        for mask in 0..8 {
            let mut weight = 1.0;
            let mut indices = [0usize; 3];
            for axis in 0..3 {
                let upper = (mask >> axis) & 1;
                weight *= if upper == 1 {
                    fraction[axis]
                } else {
                    1.0 - fraction[axis]
                };
                let coordinate = base[axis] + upper as f64;
                if coordinate < 0.0 || coordinate >= dimensions[axis] as f64 {
                    weight = 0.0;
                }
                indices[axis] = coordinate as usize;
            }
            if weight == 0.0 {
                continue;
            }
            let value =
                self.data[(indices[2] * self.height + indices[1]) * self.width + indices[0]];
            if !value.is_finite() {
                return Err(VoxelGridError::NonFiniteValue);
            }
            sum += f64::from(value) * weight;
        }
        let value = sum as f32;
        if !value.is_finite() {
            return Err(VoxelGridError::NonFiniteValue);
        }
        Ok(value)
    }

    fn validate_storage(&self) -> Result<(), VoxelGridError> {
        if value_count(self.width, self.height, self.depth)? != self.data.len() {
            return Err(VoxelGridError::InvalidStorage);
        }
        Ok(())
    }
}

fn value_count(width: usize, height: usize, depth: usize) -> Result<usize, VoxelGridError> {
    if width == 0 || height == 0 || depth == 0 {
        return Ok(0);
    }
    width
        .checked_mul(height)
        .and_then(|n| n.checked_mul(depth))
        .ok_or(VoxelGridError::DimensionOverflow)
}
