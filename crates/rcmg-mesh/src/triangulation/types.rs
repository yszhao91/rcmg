//! 原三角化公开数据合同与错误；数值拒绝独立于拓扑退化。
/// 带调用方数据的二维多边形顶点。
#[derive(Debug, Clone, PartialEq)]
pub struct PlanarPolygonVertex<T> {
    /// 二维几何坐标。
    pub point: [f64; 2],
    /// 随三角化结果传播的调用方数据。
    pub payload: T,
}

/// 多边形三角化选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PolygonTriangulationOptions {
    /// 重合点和距离退化判断容差。
    pub distance_tolerance: f64,
}

/// 多边形三角化失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolygonTriangulationError {
    /// 外环不存在。
    EmptyOuterLoop,
    /// 环不足三个点、存在重复边或面积退化。
    DegenerateLoop,
    /// 坐标或容差不是有限值。
    NonFiniteInput,
    /// 孔洞无法建立不穿越边界的可见桥。
    InvisibleHoleBridge,
    /// 多边形自交或耳切无法继续。
    InvalidPolygon,
    /// 三维多边形不共面。
    NonPlanarPolygon,
    /// 后端不能无损接收原标量、认证谓词拒绝动态范围或计数无法表示，不是轮廓退化。
    NumericalFailure,
    /// 已接受的原子约束三角化失败；容量/分配/域冲突不能当作可重试耳切。
    Constrained(crate::constrained::PlanarConstraintError),
}

impl core::fmt::Display for PolygonTriangulationError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Self::Constrained(reason) = self {
            return write!(formatter, "约束三角化失败：{reason:?}");
        }
        formatter.write_str(match self {
            Self::EmptyOuterLoop => "多边形没有外环",
            Self::DegenerateLoop => "多边形环发生退化",
            Self::NonFiniteInput => "多边形坐标或容差不是有限值",
            Self::InvisibleHoleBridge => "多边形孔洞无法建立可见桥",
            Self::InvalidPolygon => "多边形自交或耳切失败",
            Self::NonPlanarPolygon => "三维多边形不满足共面容差",
            Self::NumericalFailure => "多边形数值范围无法通过认证",
            Self::Constrained(_) => unreachable!("约束错误已单独格式化"),
        })
    }
}

#[cfg(feature = "std")]
impl std::error::Error for PolygonTriangulationError {}
