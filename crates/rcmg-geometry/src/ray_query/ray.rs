//! 射线数据、数值边界与可行动错误。
use rcmg_core::XYZ;

/// 输入坐标的绝对上限；为 f64 乘积运算保留足够指数空间。
pub const MAX_COORDINATE: f64 = 1.0e100;

/// 射线输入和形状数值错误；几何未相交用 `Ok(None)` 表示。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RayError {
    /// 输入含 NaN 或无穷。
    NonFiniteInput,
    /// 坐标或尺寸超过 f64 算法的显式数值范围。
    CoordinateOutOfRange,
    /// 射线方向为零向量。
    ZeroDirection,
    /// AABB 最小值在任意轴上大于最大值。
    InvalidBounds,
    /// 球半径为负或超出范围。
    InvalidRadius,
    /// 平面法线为零向量。
    InvalidPlaneNormal,
    /// 射线参数必须是有限非负距离。
    InvalidDistance,
    /// 中间结果超出 f64 有限范围。
    NumericalOverflow,
}

impl core::fmt::Display for RayError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let message = match self {
            Self::NonFiniteInput => "射线或图形参数必须是有限数",
            Self::CoordinateOutOfRange => "坐标或尺寸超过1e100数值范围",
            Self::ZeroDirection => "射线方向不能是零向量",
            Self::InvalidBounds => "AABB各轴最小值必须小于或等于最大值",
            Self::InvalidRadius => "球半径必须是0..=1e100内的有限数",
            Self::InvalidPlaneNormal => "平面法线不能是零向量",
            Self::InvalidDistance => "射线距离必须是有限非负数",
            Self::NumericalOverflow => "射线相交中间结果超出f64数值范围",
        };
        f.write_str(message)
    }
}

#[cfg(feature = "std")]
impl std::error::Error for RayError {}

/// 方向归一化后的三维射线；返回距离的单位与输入坐标相同。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray3 {
    origin: XYZ<f64>,
    direction: XYZ<f64>,
}

impl Ray3 {
    /// 创建射线并检查有限坐标；极大或极小但非零的方向均稳定归一化。
    pub fn new(origin: XYZ<f64>, direction: XYZ<f64>) -> Result<Self, RayError> {
        validate_point(origin)?;
        let direction = normalize(direction).ok_or_else(|| {
            if finite(direction) {
                RayError::ZeroDirection
            } else {
                RayError::NonFiniteInput
            }
        })?;
        Ok(Self { origin, direction })
    }

    /// 返回射线起点。
    pub const fn origin(&self) -> XYZ<f64> {
        self.origin
    }

    /// 返回单位方向向量。
    pub const fn direction(&self) -> XYZ<f64> {
        self.direction
    }

    /// 计算距离处的点；超出坐标数值边界时返回错误。
    pub fn point_at(&self, distance: f64) -> Result<XYZ<f64>, RayError> {
        if !distance.is_finite() || distance < 0.0 {
            return Err(RayError::InvalidDistance);
        }
        let point = self.origin + self.direction * distance;
        validate_point(point)?;
        Ok(point)
    }
}

/// 最近表面命中；三角形额外返回按顶点顺序排列的重心坐标。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayHit {
    /// 从射线起点沿单位方向的距离。
    pub distance: f64,
    /// 命中位置。
    pub point: XYZ<f64>,
    /// 三角形的三个重心权重，其余形状为 `None`。
    pub barycentric: Option<[f64; 3]>,
}

pub(super) fn validate_point(point: XYZ<f64>) -> Result<(), RayError> {
    if !finite(point) {
        return Err(RayError::NonFiniteInput);
    }
    if [point.x, point.y, point.z]
        .into_iter()
        .any(|axis| axis.abs() > MAX_COORDINATE)
    {
        return Err(RayError::CoordinateOutOfRange);
    }
    Ok(())
}

pub(super) fn normalize(vector: XYZ<f64>) -> Option<XYZ<f64>> {
    if !finite(vector) {
        return None;
    }
    let scale = vector.x.abs().max(vector.y.abs()).max(vector.z.abs());
    if scale == 0.0 {
        return None;
    }
    let scaled = XYZ::new(vector.x / scale, vector.y / scale, vector.z / scale);
    let length = scaled.x.hypot(scaled.y).hypot(scaled.z);
    Some(scaled / length)
}

pub(super) fn finite(vector: XYZ<f64>) -> bool {
    vector.x.is_finite() && vector.y.is_finite() && vector.z.is_finite()
}

pub(super) fn make_hit(
    ray: &Ray3,
    distance: f64,
    barycentric: Option<[f64; 3]>,
) -> Result<RayHit, RayError> {
    if !distance.is_finite() {
        return Err(RayError::NumericalOverflow);
    }
    if distance < 0.0 {
        return Err(RayError::InvalidDistance);
    }
    Ok(RayHit {
        distance,
        point: ray.point_at(distance)?,
        barycentric,
    })
}
