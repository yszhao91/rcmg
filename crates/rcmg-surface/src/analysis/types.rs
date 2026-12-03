//! 曲率和质量报告的单位、方向资格与失败合同。
use crate::NurbsSurfaceDifferentialError;
use rcmg_core::XYZ;
use rcmg_linalg::SpectralError;

/// 主方向的数值可分辨性；不是对曲面数学脐点的精确证明。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrincipalDirectionStatus {
    /// 两个特征值在输出精度下可分，方向仍各自允许整体反号。
    Distinct,
    /// 谱间隙不超过32倍f32机器精度乘谱尺度；只返回合法正交切向基。
    Indeterminate,
}

/// 有向主曲率信息，法向采用原解析jet的U×V约定。
#[derive(Debug, Clone)]
pub struct SurfaceCurvature {
    /// 较大的有符号主曲率，单位为模型长度的倒数。
    pub k1: f32,
    /// 较小的有符号主曲率，单位为模型长度的倒数。
    pub k2: f32,
    /// 高斯曲率k1*k2，单位为模型长度平方的倒数。
    pub gaussian: f32,
    /// 平均曲率(k1+k2)/2，单位为模型长度的倒数。
    pub mean: f32,
    /// 与k1对应的三维单位切向；方向不可分时只表示切向基。
    pub direction1: XYZ<f32>,
    /// 与k2对应的三维单位切向；方向不可分时只表示切向基。
    pub direction2: XYZ<f32>,
    /// 不将脐点或平面的任意切向基伪装成唯一主方向。
    pub direction_status: PrincipalDirectionStatus,
}

impl SurfaceCurvature {
    /// 按输出有符号主曲率分类，不用带单位的固定epsilon混比高斯/平均曲率。
    pub fn surface_type(&self) -> SurfaceType {
        if self.k1 == 0.0 && self.k2 == 0.0 {
            SurfaceType::Planar
        } else if self.k1 == 0.0 || self.k2 == 0.0 {
            SurfaceType::Cylindrical
        } else if self.k1.is_sign_positive() == self.k2.is_sign_positive() {
            SurfaceType::Elliptic
        } else {
            SurfaceType::Hyperbolic
        }
    }
}

/// 曲率符号分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceType {
    /// 两个主曲率均为零。
    Planar,
    /// 仅一个主曲率为零。
    Cylindrical,
    /// 两个主曲率同号。
    Elliptic,
    /// 两个主曲率异号。
    Hyperbolic,
}

/// 每点最紧曲率半径1/max(|k1|,|k2|)的网格采样统计，不是连续全域界。
#[derive(Debug, Clone)]
pub struct SurfaceQuality {
    /// 最小局部半径，单位为模型长度；全平坦时为正无穷。
    pub min_radius: f32,
    /// 最大局部半径；存在平坦采样点时为正无穷。
    pub max_radius: f32,
    /// 所有采样点局部半径的平均值；存在平坦点时为正无穷。
    pub avg_radius: f32,
    /// 所有采样点平均曲率的总体标准差，单位为模型长度的倒数。
    pub curvature_variation: f32,
    /// 完成解析微分和曲率分析的实际采样点数。
    pub sample_count: usize,
    /// 两个主曲率均为零的点数；与无法表示的有限半径明确区分。
    pub flat_sample_count: usize,
}

/// 曲率分析错误，不发布NaN、默认方向或部分质量统计。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceAnalysisError {
    /// 保留原解析微分错误，包括非法作者数据、越域及奇异参数。
    Differential(NurbsSurfaceDifferentialError),
    /// 一阶偏导不能构成可用的二维度量。
    SingularMetric,
    /// 原共享谱分解失败或预算内未收敛。
    Spectral(SpectralError),
    /// 中间值或输出超出其标量范围；非零值下溢也明确失败。
    NumericalRange,
    /// 每轴采样数小于2，或二维总样本超过一百万预算。
    InvalidSampling,
}

impl core::fmt::Display for SurfaceAnalysisError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Differential(error) => write!(f, "曲率解析微分失败：{error}"),
            Self::SingularMetric => f.write_str("曲率参数度量奇异"),
            Self::Spectral(error) => write!(f, "曲率特征分解失败：{error}"),
            Self::NumericalRange => f.write_str("曲率或质量统计超出标量可表示范围"),
            Self::InvalidSampling => f.write_str("曲面质量采样每轴至少2点且总数不得超过一百万"),
        }
    }
}
impl From<NurbsSurfaceDifferentialError> for SurfaceAnalysisError {
    fn from(error: NurbsSurfaceDifferentialError) -> Self {
        Self::Differential(error)
    }
}
impl From<SpectralError> for SurfaceAnalysisError {
    fn from(error: SpectralError) -> Self {
        Self::Spectral(error)
    }
}
