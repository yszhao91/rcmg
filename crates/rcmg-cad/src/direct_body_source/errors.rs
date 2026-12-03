//! 来源编解码、面印刻与同体推拉的显式失败合同。

use alloc::{boxed::Box, string::String};
use core::fmt;
use rcmg_mesh::PolygonTriangulationError;

/// 直接来源失败不修改输入来源或外部作者文档。
#[derive(Debug, Clone)]
pub enum DirectBodySourceError {
    /// 来源结构版本尚未支持。
    UnsupportedVersion(u32),
    /// 来源版本与可省略根字段不一致，禁止读取时暗中补字段。
    InvalidRootEncoding(&'static str),
    /// 声明式原生关联表/引用或全区间关系不满足v4合同。
    InvalidNativeParameter(&'static str),
    /// 旧曲面修改器仅接受一个受支持顶层壳或实体，不能丢弃其它roots。
    SurfaceEditScopeUnsupported,
    /// 公共目标根提取/输出预算失败，完整原错误保留。
    SurfaceWork(Box<rcmg_topo::ExactCompactionError>),
    /// 根共享真实拓扑；本片没有证明可独立改形后仍保连接身份。
    SurfaceWorkSharedTopology,
    /// 原公共拓扑根所有权政策拒绝来源。
    Roots(rcmg_topo::exact_validation::ExactBRepRootError),
    /// 容差必须有限且大于零。
    InvalidTolerance,
    /// 原公共拓扑不满足直接来源合同。
    InvalidTopology(&'static str),
    /// 首片只保存 Line、Plane 与 Line p-curve。
    UnsupportedGeometry(&'static str),
    /// 稳定 ID 为空或重复，不能形成无歧义引用。
    InvalidStableId(String),
    /// 指定稳定引用不存在或种类不匹配。
    MissingReference(String),
    /// 原公共多边形核拒绝轮廓。
    Polygon(PolygonTriangulationError),
    /// 原几何内核拒绝本次请求。
    Kernel(&'static str),
    /// 首片只接受单独开放平面面的首次拉伸。
    NotSingleOpenFace,
    /// 拉伸距离必须有限、非零且超过来源容差。
    InvalidDistance,
    /// 结果没有通过公共实体完整性审计。
    InvalidSolid,
    /// 当前原子操作只修改一个非空连通实体，不隐式拆成多个对象。
    NotSingleSolid,
    /// 平面分割只接受一个开放壳或一个闭合实体。
    NotSinglePlanarBody,
    /// 原公共面积测量器拒绝面域或数值预算。
    Area(crate::exact_face_area::ExactFaceAreaError),
    /// 原公共平面坐标适配器拒绝坐标架、共面性或参数预算。
    PlanarCoordinates(crate::exact_planar_pcurve::PlanarPCurveError),
    /// 保留公共拓扑报告，禁止把不同引用/壳体/流形错误混成无详情文本。
    TopologyValidation(Box<rcmg_topo::ExactBRepValidationReport>),
    /// 绘制轮廓触及或穿过已有面边界，首片不猜测开放线/触边归属。
    BoundaryCrossing,
    /// 原拓扑闭环分裂拒绝请求。
    FaceSplit(rcmg_topo::FaceSplitError),
    /// 原孔环归属器拒绝含歧义的闭环。
    LoopAssignment(crate::ExactLoopAssignmentError),
    /// 原实体布尔拒绝请求，保留完整类型且避免扩大每个Result的栈尺寸。
    Boolean(Box<crate::exact_brep_boolean::ExactBrepBooleanError>),
    /// 局部开放壳推拉只接受一个保留其它面的开放壳。
    NotSingleOpenShell,
    /// 首片未能证明拟定方向不会扫过其它作者表面。
    OpenShellPullUnsupported(&'static str),
    /// 原缝合器拒绝拓扑拼接，错误不被降级或忽略。
    Sewing(Box<crate::exact_brep_sewing::ExactBRepSewingError>),
    /// 开放壳重分割复用原Line端口/native证书；保留具体typed失败。
    Repartition(Box<super::line::DirectBodyLineError>),
    /// 同平面域内部相交无法在公共预算内确证。
    ParameterOverlap(rcmg_topo::ParameterInteriorOverlapError),
    /// 已验证Line/Plane工作域的给定f32边界正面积相交查询失败，保留原typed原因。
    ParameterF32Overlap(rcmg_topo::pcurve_domain::ParameterF32BoundaryOverlapError),
    /// 原Topo存储端口边界采样拒绝；保原错误，不把失败当空域或近点焊接。
    ParameterBoundarySampling(Box<rcmg_topo::tessellation::TessellationError>),
}

impl fmt::Display for DirectBodySourceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedVersion(value) => write!(formatter, "直接来源版本不支持: {value}"),
            Self::InvalidRootEncoding(reason) => write!(formatter, "直接来源根编码无效: {reason}"),
            Self::InvalidNativeParameter(reason) => write!(formatter, "原生参数关联无效: {reason}"),
            Self::SurfaceEditScopeUnsupported => formatter
                .write_str("现曲面编辑仅支持单一开放壳或实体来源；混合/低维roots尚未实现保留重并"),
            Self::SurfaceWork(error) => write!(formatter, "推拉目标工作域拒绝: {error}"),
            Self::SurfaceWorkSharedTopology => {
                formatter.write_str("推拉目标与其它根共享真实子形，尚无保连接身份的独立替换证书")
            }
            Self::Roots(error) => write!(formatter, "直接来源所有权无效: {error}"),
            Self::InvalidTolerance => formatter.write_str("直接来源容差必须有限且大于零"),
            Self::InvalidTopology(value) => write!(formatter, "直接来源拓扑无效: {value}"),
            Self::UnsupportedGeometry(value) => write!(formatter, "直接来源几何尚未支持: {value}"),
            Self::InvalidStableId(value) => {
                write!(formatter, "直接来源稳定ID为空、重复或被复用: {value}")
            }
            Self::MissingReference(value) => {
                write!(formatter, "直接来源稳定引用不存在或种类不匹配: {value}")
            }
            Self::Polygon(value) => write!(formatter, "直接面轮廓无效: {value}"),
            Self::Kernel(value) => write!(formatter, "直接来源公共内核失败: {value}"),
            Self::NotSingleOpenFace => formatter.write_str("首片只支持单独开放平面面的首次拉伸"),
            Self::InvalidDistance => formatter.write_str("直接拉伸距离必须有限、非零且超过容差"),
            Self::InvalidSolid => formatter.write_str("直接拉伸结果未通过实体完整性审计"),
            Self::NotSingleSolid => formatter.write_str("本操作要求一个非空连通闭合实体"),
            Self::NotSinglePlanarBody => formatter.write_str("平面印刻要求单开放壳或单闭合实体"),
            Self::Area(error) => write!(formatter, "直接印刻面积审计失败: {error}"),
            Self::PlanarCoordinates(error) => {
                write!(formatter, "直接来源原生平面参数无效: {error}")
            }
            Self::TopologyValidation(report) => {
                write!(formatter, "直接来源拓扑准入失败: {:?}", report.issues)
            }
            Self::BoundaryCrossing => {
                formatter.write_str("首片轮廓必须严格位于面内部，不能触边或越界")
            }
            Self::FaceSplit(error) => write!(formatter, "直接印刻面分裂失败: {error}"),
            Self::LoopAssignment(error) => write!(formatter, "直接印刻孔归属失败: {error}"),
            Self::Boolean(error) => write!(formatter, "直接推拉实体布尔失败: {error}"),
            Self::NotSingleOpenShell => {
                formatter.write_str("局部推拉要求一个保留其它面的合法开放壳")
            }
            Self::OpenShellPullUnsupported(reason) => {
                write!(formatter, "开放壳推拉未获安全证书: {reason}")
            }
            Self::Repartition(error) => write!(formatter, "开放壳侧壁重分割失败: {error}"),
            Self::Sewing(error) => write!(formatter, "开放壳精确缝合失败: {error}"),
            Self::ParameterOverlap(error) => write!(formatter, "共面域内部相交准入失败: {error}"),
            Self::ParameterF32Overlap(error) => {
                write!(formatter, "给定f32共面域内部相交准入失败: {error}")
            }
            Self::ParameterBoundarySampling(error) => {
                write!(formatter, "原端口边界采样失败: {error:?}")
            }
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for DirectBodySourceError {}
