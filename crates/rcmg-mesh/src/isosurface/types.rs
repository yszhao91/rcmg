//! 输入只借标量采样，位置与间距由调用方在同一长度单位提供。
use core::fmt;

/// x 最快、随后 y/z 的规则网格；采样点数量为 dimensions 的乘积。
#[derive(Clone, Copy, Debug)]
pub struct ScalarGrid<'a> {
    /// 每轴采样点数，至少两个点才能形成单元。
    pub dimensions: [usize; 3],
    /// 标量值，索引为 `(z * ny + y) * nx + x`。
    pub values: &'a [f32],
}

/// 工作量及分配数量上限；不包含调用方已持有的采样数组。
#[derive(Clone, Copy, Debug)]
pub struct IsosurfaceLimits {
    /// 最多遍历单元数。
    pub max_cells: usize,
    /// 最多输出顶点数。
    pub max_vertices: usize,
    /// 最多输出三角形数。
    pub max_triangles: usize,
    /// 滚动两层缓存的 usize 槽位数上限，实际需要 `8 * nx * ny`。
    pub max_cache_entries: usize,
}
impl Default for IsosurfaceLimits {
    fn default() -> Self {
        Self {
            max_cells: 16_777_216,
            max_vertices: 4_194_304,
            max_triangles: 8_388_608,
            max_cache_entries: 8_388_608,
        }
    }
}

/// 几何和资源合同；低于 iso_level 的区域为内侧，三角形朝向高值侧。
#[derive(Clone, Copy, Debug)]
pub struct IsosurfaceOptions {
    /// 等值阈值，使用与标量采样相同的单位。
    pub iso_level: f32,
    /// 第零采样点的位置，单位由消费者明确（例如米）。
    pub origin: [f64; 3],
    /// 正有限轴向间距，与 origin 同单位，允许各向异性。
    pub spacing: [f64; 3],
    /// 本次工作与输出上限。
    pub limits: IsosurfaceLimits,
}
impl Default for IsosurfaceOptions {
    fn default() -> Self {
        Self {
            iso_level: 0.0,
            origin: [0.0; 3],
            spacing: [1.0; 3],
            limits: IsosurfaceLimits::default(),
        }
    }
}

/// 验证失败返回错误，不发布部分网格或将失败伪装为空结果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsosurfaceError {
    /// 尺寸小于两点、乘积溢出或载荷长度不匹配。
    InvalidDimensions,
    /// 标量值或阈值非有限。
    NonFiniteValue,
    /// 原点或间距无效，或输出 f32 不能区分相邻网格坐标。
    InvalidCoordinates,
    /// 单元、缓存、顶点或三角形数量超预算。
    Capacity,
    /// 无法预留所需内存。
    Allocation,
}
impl fmt::Display for IsosurfaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidDimensions => "等值面网格尺寸或采样数量无效",
            Self::NonFiniteValue => "等值面采样或阈值非有限",
            Self::InvalidCoordinates => "等值面坐标或间距无法表示",
            Self::Capacity => "等值面计算超过数量预算",
            Self::Allocation => "等值面内存预留失败",
        })
    }
}
