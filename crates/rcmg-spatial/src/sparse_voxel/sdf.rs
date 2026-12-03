use super::field::{SparseVoxelError, SparseVoxelField, VoxelCoordinate};

/// 窄带 SDF 输入错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NarrowBandSdfError {
    InvalidHalfWidth,
    NonFiniteDistance,
    Storage(SparseVoxelError),
}

impl From<SparseVoxelError> for NarrowBandSdfError {
    fn from(value: SparseVoxelError) -> Self {
        Self::Storage(value)
    }
}

/// 带外值保持未知的稀疏窄带有符号距离场。
#[derive(Debug)]
pub struct NarrowBandSdf {
    half_width: f64,
    field: SparseVoxelField<f64>,
}

/// 同一三线性单元中的距离和物理空间梯度。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NarrowBandSdfSample {
    pub distance: f64,
    pub gradient: [f64; 3],
}

impl NarrowBandSdf {
    pub fn new(brick_side: u16, half_width: f64) -> Result<Self, NarrowBandSdfError> {
        if !half_width.is_finite() || half_width <= 0.0 {
            return Err(NarrowBandSdfError::InvalidHalfWidth);
        }
        Ok(Self {
            half_width,
            field: SparseVoxelField::new(brick_side)?,
        })
    }

    pub const fn half_width(&self) -> f64 {
        self.half_width
    }

    pub fn field(&self) -> &SparseVoxelField<f64> {
        &self.field
    }

    /// 带内写入距离，带外写入会移除旧样本。
    pub fn set_distance(
        &mut self,
        coordinate: VoxelCoordinate,
        distance: f64,
    ) -> Result<(), NarrowBandSdfError> {
        if !distance.is_finite() {
            return Err(NarrowBandSdfError::NonFiniteDistance);
        }
        if distance.abs() <= self.half_width {
            self.field.insert(coordinate, distance);
        } else {
            self.field.remove(coordinate);
        }
        Ok(())
    }

    pub fn distance(&self, coordinate: VoxelCoordinate) -> Option<f64> {
        self.field.get(coordinate).copied()
    }

    /// 八角样本全部已知时执行三线性插值，否则保持未知。
    pub fn sample_trilinear(&self, coordinate: [f64; 3]) -> Option<f64> {
        self.sample_trilinear_with_gradient(coordinate, [1.0; 3])
            .map(|sample| sample.distance)
    }

    /// 同时计算三线性距离与解析梯度，并按物理体素尺寸缩放。
    pub fn sample_trilinear_with_gradient(
        &self,
        coordinate: [f64; 3],
        voxel_size: [f64; 3],
    ) -> Option<NarrowBandSdfSample> {
        if coordinate.iter().any(|value| !value.is_finite()) {
            return None;
        }
        if voxel_size
            .iter()
            .any(|value| !value.is_finite() || *value <= 0.0)
        {
            return None;
        }
        let base = [
            floor_i32(coordinate[0])?,
            floor_i32(coordinate[1])?,
            floor_i32(coordinate[2])?,
        ];
        let fraction = [
            coordinate[0] - f64::from(base[0]),
            coordinate[1] - f64::from(base[1]),
            coordinate[2] - f64::from(base[2]),
        ];
        let mut distance = 0.0;
        let mut gradient = [0.0; 3];
        for z in 0..=1 {
            for y in 0..=1 {
                for x in 0..=1 {
                    let sample = VoxelCoordinate::new(
                        base[0].checked_add(x)?,
                        base[1].checked_add(y)?,
                        base[2].checked_add(z)?,
                    );
                    let value = self.distance(sample)?;
                    let weights = [
                        axis_weight(fraction[0], x),
                        axis_weight(fraction[1], y),
                        axis_weight(fraction[2], z),
                    ];
                    distance += value * weights[0] * weights[1] * weights[2];
                    gradient[0] += value * axis_derivative(x) * weights[1] * weights[2];
                    gradient[1] += value * weights[0] * axis_derivative(y) * weights[2];
                    gradient[2] += value * weights[0] * weights[1] * axis_derivative(z);
                }
            }
        }
        for axis in 0..3 {
            gradient[axis] /= voxel_size[axis];
        }
        Some(NarrowBandSdfSample { distance, gradient })
    }
}

fn floor_i32(value: f64) -> Option<i32> {
    let floor = value.floor();
    (floor >= f64::from(i32::MIN) && floor <= f64::from(i32::MAX)).then_some(floor as i32)
}

fn axis_weight(fraction: f64, offset: i32) -> f64 {
    if offset == 0 {
        1.0 - fraction
    } else {
        fraction
    }
}

fn axis_derivative(offset: i32) -> f64 {
    if offset == 0 { -1.0 } else { 1.0 }
}
