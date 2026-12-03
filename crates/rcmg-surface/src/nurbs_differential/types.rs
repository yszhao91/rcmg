//! 解析位置/微分的公共数据及失败合同。
use core::fmt;
use rcmg_core::XYZ;

/// NURBS 参数点处的二阶微分射流，默认保留公开接口的f32表示。
/// 参数单位会改变导数量级；内部分析使用同一求导核的f64结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NurbsSurfaceJet<T = f32> {
    /// 曲面位置。
    pub point: XYZ<T>,
    /// U 一阶偏导。
    pub derivative_u: XYZ<T>,
    /// V 一阶偏导。
    pub derivative_v: XYZ<T>,
    /// U 二阶偏导。
    pub derivative_uu: XYZ<T>,
    /// U/V 混合二阶偏导。
    pub derivative_uv: XYZ<T>,
    /// V 二阶偏导。
    pub derivative_vv: XYZ<T>,
    /// U×V 单位法向。
    pub normal: XYZ<T>,
}

/// NURBS 曲面解析微分错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NurbsSurfaceDifferentialError {
    /// 控制网格、权重或节点布局无效。
    InvalidLayout,
    /// 参数不在有效节点域内。
    ParameterOutOfDomain,
    /// 输入含非有限值、非正权重，或结果溢出/非零下溢到输出表示范围之外。
    NonFiniteData,
    /// 有理分母退化。
    DegenerateWeight,
    /// 一阶偏导不能形成曲面法向。
    SingularFrame,
}

impl fmt::Display for NurbsSurfaceDifferentialError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidLayout => "NURBS 曲面控制网格、权重或节点布局无效",
            Self::ParameterOutOfDomain => "NURBS 曲面参数超出有效节点域",
            Self::NonFiniteData => "NURBS 曲面含非有限/非正权重数据或结果超出f32范围",
            Self::DegenerateWeight => "NURBS 曲面有理分母退化",
            Self::SingularFrame => "NURBS 曲面微分标架奇异",
        })
    }
}

#[cfg(feature = "std")]
impl std::error::Error for NurbsSurfaceDifferentialError {}
