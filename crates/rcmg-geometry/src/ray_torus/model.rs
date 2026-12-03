use rcmg_scalar::PolynomialError;

/// 环面根求解选项；坐标、半径、几何容差必须使用同一长度单位。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TorusIntersectionOptions {
    /// 根参数 t 的绝对容差；仅单位方向时才等于空间长度。
    pub parameter_tolerance: f64,
    /// 输出参数对应点到解析支撑面的最大长度偏差。
    pub geometric_tolerance: f64,
    /// 归一化四次多项式的相对残差容差，不是空间长度。
    pub value_tolerance: f64,
    /// Scalar 根隔离最大二分深度；耗尽不会返回未认证命中。
    pub max_subdivisions: u16,
}

impl Default for TorusIntersectionOptions {
    fn default() -> Self {
        Self {
            parameter_tolerance: 1e-6,
            geometric_tolerance: 1e-6,
            value_tolerance: 1e-10,
            max_subdivisions: 80,
        }
    }
}

/// 环面求交失败；与成功但没有实交点明确区分。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorusIntersectionError {
    /// 射线包含非有限值或零方向。
    InvalidRay,
    /// 中心/轴/半径非法；轴必须非零，两半径必须正有限。
    InvalidTorus,
    /// 容差或细分深度非法。
    InvalidOptions,
    /// 半径比例超出当前支持范围，保守拒绝极薄管壁，不宣称空集或少根完整。
    ConditioningLimit,
    /// 公共实根隔离失败。
    RootIsolation(PolynomialError),
    /// 细分预算不足，不能报告完整命中集合。
    SubdivisionLimit,
    /// 根数量、区间或解析表面残差无法通过复核。
    InconsistentRoots,
    /// f32 参数无法表达互异根或满足请求的几何精度。
    UnrepresentableOutput,
}

impl core::fmt::Display for TorusIntersectionError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidRay => f.write_str("环面射线包含非法值或零方向"),
            Self::InvalidTorus => f.write_str("环面中心、轴或半径非法"),
            Self::InvalidOptions => f.write_str("环面求交容差或预算非法"),
            Self::ConditioningLimit => f.write_str("环面半径比例超出当前支持范围"),
            Self::RootIsolation(error) => write!(f, "环面实根隔离失败: {error}"),
            Self::SubdivisionLimit => f.write_str("环面实根隔离预算耗尽"),
            Self::InconsistentRoots => f.write_str("环面根集合或解析残差不满足合同"),
            Self::UnrepresentableOutput => f.write_str("环面交点无法以 f32 参数满足请求精度"),
        }
    }
}
