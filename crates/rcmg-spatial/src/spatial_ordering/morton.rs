use alloc::vec::Vec;
use core::fmt;

use rcmg_core::XYZ;
use rcmg_geometry::AABB;

/// 三维 `u64` Morton 码为每个坐标保留的位数。
pub const MORTON_3D_AXIS_BITS: u8 = 21;
/// 三维 Morton 坐标的最大值。
pub const MORTON_3D_AXIS_MAX: u32 = (1_u32 << MORTON_3D_AXIS_BITS) - 1;

/// 二维 Morton 码，完整交错两个 `u32` 坐标。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MortonCode2(u64);

impl MortonCode2 {
    /// 编码二维整数坐标。
    #[must_use]
    pub const fn encode(x: u32, y: u32) -> Self {
        Self(spread_bits_2(x) | (spread_bits_2(y) << 1))
    }

    /// 解码为原始二维整数坐标。
    #[must_use]
    pub const fn decode(self) -> MortonCoordinates2 {
        MortonCoordinates2 {
            x: compact_bits_2(self.0),
            y: compact_bits_2(self.0 >> 1),
        }
    }

    /// 返回可用于排序、分页和序列化的无符号编码。
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// 三维 Morton 码，交错三个最多 21 位的坐标。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MortonCode3(u64);

impl MortonCode3 {
    /// 编码三维整数坐标，拒绝静默截断超出 21 位的输入。
    pub fn encode(x: u32, y: u32, z: u32) -> Result<Self, MortonError> {
        validate_coordinate("x", x)?;
        validate_coordinate("y", y)?;
        validate_coordinate("z", z)?;
        Ok(Self(
            spread_bits_3(x) | (spread_bits_3(y) << 1) | (spread_bits_3(z) << 2),
        ))
    }

    /// 解码为原始三维整数坐标。
    #[must_use]
    pub const fn decode(self) -> MortonCoordinates3 {
        MortonCoordinates3 {
            x: compact_bits_3(self.0),
            y: compact_bits_3(self.0 >> 1),
            z: compact_bits_3(self.0 >> 2),
        }
    }

    /// 返回可用于 radix sort、分页和序列化的无符号编码。
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// 二维 Morton 解码结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MortonCoordinates2 {
    pub x: u32,
    pub y: u32,
}

/// 三维 Morton 解码结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MortonCoordinates3 {
    pub x: u32,
    pub y: u32,
    pub z: u32,
}

/// 将连续三维坐标映射到固定深度 Morton 网格。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MortonQuantizer3 {
    bounds: AABB,
    depth: u8,
    axis_max: u32,
}

impl MortonQuantizer3 {
    /// 创建量化器。深度范围为 1 到 21，退化轴确定性映射到零。
    pub fn new(bounds: AABB, depth: u8) -> Result<Self, MortonError> {
        if !(1..=MORTON_3D_AXIS_BITS).contains(&depth) {
            return Err(MortonError::InvalidDepth { depth });
        }
        if !valid_bounds(bounds) {
            return Err(MortonError::InvalidBounds);
        }
        Ok(Self {
            bounds,
            depth,
            axis_max: (1_u32 << depth) - 1,
        })
    }

    #[must_use]
    pub const fn bounds(&self) -> AABB {
        self.bounds
    }

    #[must_use]
    pub const fn depth(&self) -> u8 {
        self.depth
    }

    /// 量化点坐标；边界外的有限坐标被夹到最近边界。
    pub fn quantize(&self, point: XYZ<f32>) -> Result<MortonCoordinates3, MortonError> {
        if !finite_point(point) {
            return Err(MortonError::NonFinitePoint);
        }
        Ok(MortonCoordinates3 {
            x: quantize_axis(point.x, self.bounds.min.x, self.bounds.max.x, self.axis_max),
            y: quantize_axis(point.y, self.bounds.min.y, self.bounds.max.y, self.axis_max),
            z: quantize_axis(point.z, self.bounds.min.z, self.bounds.max.z, self.axis_max),
        })
    }

    /// 量化并编码一个连续三维点。
    pub fn encode(&self, point: XYZ<f32>) -> Result<MortonCode3, MortonError> {
        let coordinate = self.quantize(point)?;
        MortonCode3::encode(coordinate.x, coordinate.y, coordinate.z)
    }
}

/// 带稳定业务标识的 Morton 排序结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MortonEntry<I> {
    pub code: MortonCode3,
    pub id: I,
}

/// 量化并按 Morton 码排序；相同空间码使用稳定 ID 确定次序。
pub fn order_points_by_morton<I, E>(
    quantizer: &MortonQuantizer3,
    entries: E,
) -> Result<Vec<MortonEntry<I>>, MortonError>
where
    I: Ord,
    E: IntoIterator<Item = (I, XYZ<f32>)>,
{
    let mut ordered = entries
        .into_iter()
        .map(|(id, point)| {
            Ok(MortonEntry {
                code: quantizer.encode(point)?,
                id,
            })
        })
        .collect::<Result<Vec<_>, MortonError>>()?;
    ordered.sort_by(|left, right| left.code.cmp(&right.code).then(left.id.cmp(&right.id)));
    Ok(ordered)
}

/// Morton 编码和量化失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MortonError {
    CoordinateOutOfRange { axis: &'static str, value: u32 },
    InvalidDepth { depth: u8 },
    InvalidBounds,
    NonFinitePoint,
}

impl fmt::Display for MortonError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CoordinateOutOfRange { axis, value } => write!(
                formatter,
                "Morton {axis} 坐标 {value} 超出最大值 {MORTON_3D_AXIS_MAX}"
            ),
            Self::InvalidDepth { depth } => {
                write!(formatter, "Morton 量化深度 {depth} 不在 1..=21")
            }
            Self::InvalidBounds => formatter.write_str("Morton 量化边界无效"),
            Self::NonFinitePoint => formatter.write_str("Morton 量化点必须为有限坐标"),
        }
    }
}

fn validate_coordinate(axis: &'static str, value: u32) -> Result<(), MortonError> {
    (value <= MORTON_3D_AXIS_MAX)
        .then_some(())
        .ok_or(MortonError::CoordinateOutOfRange { axis, value })
}

fn valid_bounds(bounds: AABB) -> bool {
    finite_point(bounds.min)
        && finite_point(bounds.max)
        && bounds.min.x <= bounds.max.x
        && bounds.min.y <= bounds.max.y
        && bounds.min.z <= bounds.max.z
}

fn finite_point(point: XYZ<f32>) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

fn quantize_axis(value: f32, minimum: f32, maximum: f32, axis_max: u32) -> u32 {
    if maximum <= minimum {
        return 0;
    }
    let normalized = ((value - minimum) / (maximum - minimum)).clamp(0.0, 1.0);
    (normalized * axis_max as f32 + 0.5) as u32
}

const fn spread_bits_2(value: u32) -> u64 {
    let mut bits = value as u64;
    bits = (bits | bits << 16) & 0x0000_ffff_0000_ffff;
    bits = (bits | bits << 8) & 0x00ff_00ff_00ff_00ff;
    bits = (bits | bits << 4) & 0x0f0f_0f0f_0f0f_0f0f;
    bits = (bits | bits << 2) & 0x3333_3333_3333_3333;
    (bits | bits << 1) & 0x5555_5555_5555_5555
}

const fn compact_bits_2(value: u64) -> u32 {
    let mut bits = value & 0x5555_5555_5555_5555;
    bits = (bits | bits >> 1) & 0x3333_3333_3333_3333;
    bits = (bits | bits >> 2) & 0x0f0f_0f0f_0f0f_0f0f;
    bits = (bits | bits >> 4) & 0x00ff_00ff_00ff_00ff;
    bits = (bits | bits >> 8) & 0x0000_ffff_0000_ffff;
    ((bits | bits >> 16) & 0xffff_ffff) as u32
}

const fn spread_bits_3(value: u32) -> u64 {
    let mut bits = (value as u64) & 0x1f_ffff;
    bits = (bits | bits << 32) & 0x001f_0000_0000_ffff;
    bits = (bits | bits << 16) & 0x001f_0000_ff00_00ff;
    bits = (bits | bits << 8) & 0x100f_00f0_0f00_f00f;
    bits = (bits | bits << 4) & 0x10c3_0c30_c30c_30c3;
    (bits | bits << 2) & 0x1249_2492_4924_9249
}

const fn compact_bits_3(value: u64) -> u32 {
    let mut bits = value & 0x1249_2492_4924_9249;
    bits = (bits ^ bits >> 2) & 0x10c3_0c30_c30c_30c3;
    bits = (bits ^ bits >> 4) & 0x100f_00f0_0f00_f00f;
    bits = (bits ^ bits >> 8) & 0x001f_0000_ff00_00ff;
    bits = (bits ^ bits >> 16) & 0x001f_0000_0000_ffff;
    ((bits ^ bits >> 32) & 0x1f_ffff) as u32
}
