//! Line的能力/预算/结果；无面、无变化和typed拒绝不伪装成面编辑成功。
use super::super::{DirectBodyEvolution, DirectBodySource, DirectBodySourceError};
use alloc::{boxed::Box, string::String, vec::Vec};
use core::fmt;
use rcmg_topo::planar_arrangement::PlanarDiagnostic;

/// Source总读取、冷全网资格和实际编辑闭包的显式上限；默认编辑闭包为64条边。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectBodyLineBudget {
    /// 原生表/引用总量及冷资格端口、独立pair和Spatial查询额度；各计数域独立，查询跨阶段累计。
    pub max_source_elements: usize,
    /// 本笔K闭包的原边、新Line及输出原子边预算，包含完整Face外/孔环及真实相连组件。
    pub max_plane_edges: usize,
    /// 实际编辑有向原子边及认证端口上限；旧Metric路径仍保最坏2*n*n前置门。
    pub max_arrangement_half_edges: usize,
}

impl Default for DirectBodyLineBudget {
    fn default() -> Self {
        Self {
            max_source_elements: 100_000,
            max_plane_edges: 64,
            max_arrangement_half_edges: 8192,
        }
    }
}

/// Line成功变化的唯一源候选；历史/Writer仍由原作者宿主管理。
#[derive(Debug, Clone)]
pub struct DirectBodyLineChange {
    /// 保持原载体绑定，替换这一份源，不新增entity。
    pub source: DirectBodySource,
    /// 只含公共结果可证明的元素演化。
    pub evolution: DirectBodyEvolution,
    /// 本笔真正新增覆盖的边；不是全部generated元素。
    /// 包含笔若只引入原边切点可为空，Changed/续笔以真实端点与演化收据为准。
    pub inserted_edges: Vec<String>,
    /// 输入start/end在本次发布源中的真实Vertex稳定ID，保持输入顺序；不由近坐标反查。
    pub endpoint_vertices: [String; 2],
    /// 仅闭圈产生唯一内面时提供；开放链为None。
    pub primary_face: Option<String>,
}

/// 原必产面的imprint/extrude结果保原合同；Line单独表达真正NoOp/可选面。
#[derive(Debug, Clone)]
pub enum DirectBodyLineEditResult {
    /// 原来源不变，不消耗allocator，不要求宿主推进修订/清Redo。
    NoOp,
    /// 同一来源的一次真实修改；Box仅限制枚举栈尺寸，不复制来源。
    Changed(Box<DirectBodyLineChange>),
}

/// 不支持输入与坏几何均明确拒绝，不能留下部分作者或丢失旧roots。
#[derive(Debug, Clone)]
pub enum DirectBodyLineError {
    /// 原source/坐标/拓扑/分面器的完整typed错误。
    Source(Box<DirectBodySourceError>),
    /// 来源、曲线对或输出工作超预算。
    Budget,
    /// 输入UV或其源平面映射不是有限值。
    NonFiniteInput,
    /// 零长/预算内小段，或不能证明超过来源长度容差。
    DegenerateOrUncertainLine,
    /// 当前来源的几何种类或Plane组投影尚未获得同一真实线网证书。
    UnsupportedSource,
    /// 严格几何Plane组、有效Face方向或原生Frame映射证书不成立。
    UncertifiedPlaneGroup,
    /// 原公共排列报告；source_id是完整Source边槽（pending为追加槽），不因K重编号，非持久ID。
    Arrangement(Vec<PlanarDiagnostic<usize>>),
    /// 关系无法认证为本片支持的精确开放直线网络。
    UnsupportedIntersection,
    /// 唯一公共批切分器拒绝；保留完整typed错误。
    Split(rcmg_topo::EdgeSplitBatchError),
    /// 原共面拓扑面片归属/分类器拒绝。
    PlanarPatch(rcmg_topo::PlanarFacePatchError),
    /// 公共排列的共享开放链提取拒绝；不丢弃分叉或新闭圈。
    PlanarChain(rcmg_topo::planar_arrangement::PlanarOpenChainError),
    /// 原开放链分面器拒绝。
    OpenFaceSplit(rcmg_topo::OpenFaceSplitError),
    /// 公共节点/原生参数的精确表示或旧顶点身份关系不能证明。
    UncertifiedJunction,
    /// 区域分类/所有权/压实阶段的固定原因；不以打印或私有状态替代产品错误。
    RegionClassification(&'static str),
    /// 公共Topo区域装配的原typed错误；预算仍由原Budget variant返回。
    RegionAssembly(rcmg_topo::PlanarBRepRegionError),
    /// 本次区域装配、材料归属或容器所有权尚未获得完整证书。
    UnsupportedRegion,
}

impl From<DirectBodySourceError> for DirectBodyLineError {
    fn from(value: DirectBodySourceError) -> Self {
        Self::Source(Box::new(value))
    }
}

impl fmt::Display for DirectBodyLineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Source(error) => write!(f, "直接Line来源被拒绝: {error}"),
            Self::Budget => f.write_str("直接Line来源或排列超出显式工作预算"),
            Self::NonFiniteInput => f.write_str("直接Line输入不能映射为有限源点"),
            Self::DegenerateOrUncertainLine => f.write_str("直接Line非零长度尚未获得证书"),
            Self::UncertifiedPlaneGroup => {
                f.write_str("直接Line的Plane支撑、有效方向或原生参数映射证书未通过")
            }
            Self::UnsupportedSource => f.write_str("直接Line首片不支持当前来源/根/平面范围"),
            Self::Arrangement(report) => write!(f, "原公共平面排列拒绝Line: {report:?}"),
            Self::UnsupportedIntersection => f.write_str("直接Line关系不属于确证开放直线网络"),
            Self::Split(error) => write!(f, "直接Line公共批切分失败: {error}"),
            Self::PlanarPatch(error) => write!(f, "直接Line共面面片被拒绝: {error:?}"),
            Self::PlanarChain(error) => write!(f, "直接Line公共分隔链被拒绝: {error:?}"),
            Self::OpenFaceSplit(error) => write!(f, "直接Line开放链分面失败: {error}"),
            Self::UncertifiedJunction => f.write_str("直接Line端点连接无法由原身份精确证明"),
            Self::RegionClassification(reason) => write!(f, "直接Line区域分类失败: {reason}"),
            Self::RegionAssembly(error) => write!(f, "直接Line区域装配失败: {error}"),
            Self::UnsupportedRegion => f.write_str("直接Line区域装配或容器所有权证书未通过"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for DirectBodyLineError {}
