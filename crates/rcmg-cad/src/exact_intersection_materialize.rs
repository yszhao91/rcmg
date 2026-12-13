//! 交线闭环到 B-Rep 边、p-curve 和分裂面的事务化实体化。

extern crate alloc;

mod closed;
mod diagnostic;
pub(crate) mod node_vertices;

use alloc::{boxed::Box, vec::Vec};
use core::fmt;
use rcmg_topo::{BRepTopology, FaceId, FaceSplitResult};

use crate::exact_intersection_trim::FaceParameterization;
use crate::{
    ExactAnalyticSurface, ExactIntersectionGraph, FaceIntersectionChain, IntersectionComponent,
    IntersectionComponentKind, IntersectionEdgeId, IntersectionFaceRef,
    MaterializedIntersectionEdge, build_face_intersection_chain,
};

pub use diagnostic::{
    BoundaryResidualDiagnostic, IntersectionProjectionDiagnostic, IntersectionProjectionStage,
    OpenChainEndpoint,
};

/// 闭环实体化和面分裂结果。
#[derive(Debug, Clone, PartialEq)]
pub struct MaterializedFaceSplit {
    /// 面分裂映射。
    pub split: FaceSplitResult,
    /// 交线图边到 B-Rep 边的映射。
    pub edges: Vec<MaterializedIntersectionEdge>,
}

/// 交线实体化选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IntersectionMaterializeOptions {
    /// 三维顶点复用容差。
    pub geometric_tolerance: f32,
    /// 参数曲线最大弦偏差。
    pub parameter_tolerance: f32,
    /// 参数投影容差。
    pub surface_tolerance: f32,
    /// 参数曲线最大递归深度。
    pub max_depth: u8,
}

impl Default for IntersectionMaterializeOptions {
    fn default() -> Self {
        Self {
            geometric_tolerance: 1.0e-6,
            parameter_tolerance: 1.0e-6,
            surface_tolerance: 1.0e-7,
            max_depth: 20,
        }
    }
}

/// 交线实体化错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntersectionMaterializeError {
    /// 选项包含非法容差或深度。
    InvalidOptions,
    /// 组件不是可排序的闭环。
    InvalidComponent,
    /// 闭合交线的图节点与解析曲线端点超过有界累计容差。
    ClosedEndpointResidualExceeded {
        /// 发生超差的权威图边。
        graph_edge: IntersectionEdgeId,
        /// `true` 表示起点，`false` 表示终点。
        start: bool,
        /// 实测三维残差的浮点位模式。
        residual_bits: u32,
        /// 允许累计预算的浮点位模式。
        budget_bits: u32,
    },
    /// 组件交边不属于指定来源面。
    FaceMismatch,
    /// 曲线转换失败。
    CurveConversion,
    /// 曲面参数投影失败。
    Projection,
    /// 曲面参数投影失败并保留确定性数值上下文。
    ProjectionDiagnostic(Box<IntersectionProjectionDiagnostic>),
    /// 支持的平面闭式投影失败，保留具体共面或框架诊断。
    PlanarProjection(crate::exact_planar_pcurve::PlanarPCurveError),
    /// 参数曲线达到递归上限。
    SubdivisionLimit,
    /// 面分裂失败。
    FaceSplit,
    /// 闭合交线在参数域内没有可分辨面积。
    DegenerateClosedLoop,
    /// 开放链端点无法锚定到面边界。
    BoundaryAnchor(rcmg_topo::FaceBoundaryAnchorError),
    /// 开放链端点最近边界残差超过有界恢复上限。
    BoundaryResidualExceeded(Box<BoundaryResidualDiagnostic>),
    /// 开放链端点不是外环到外环的当前支持情形。
    UnsupportedBoundaryTopology,
    /// 开放链拓扑面分裂失败。
    OpenFaceSplit(rcmg_topo::OpenFaceSplitError),
    /// 不同边界分量的事务连接失败，保留Topo原始错误。
    BoundaryJoin(rcmg_topo::FaceBoundaryJoinError),
    /// 开放链分裂后的参数域无法建立，保留具体面与底层诊断。
    OpenPartitionDomain {
        /// 无法建立参数域的分区面。
        face: FaceId,
        /// p-curve 域构建的具体错误。
        error: rcmg_topo::PCurveDomainError,
    },
    /// 开放链分裂产生了浮点坐标无法表达面积的零测度面。
    DegenerateOpenPartition(FaceId),
    /// 原有孔环无法自动分配到闭环两侧。
    LoopAssignment(crate::ExactLoopAssignmentError),
}

impl fmt::Display for IntersectionMaterializeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidOptions => "交线实体化选项非法",
            Self::InvalidComponent => "交线组件不是有效闭环",
            Self::ClosedEndpointResidualExceeded { .. } => "闭合交线图节点与解析端点超差",
            Self::FaceMismatch => "交线组件不属于指定来源面",
            Self::CurveConversion => "解析交线无法转换为 B-Rep 曲线",
            Self::Projection => "交线无法投影到目标曲面参数域",
            Self::ProjectionDiagnostic(_) => "交线无法投影到目标曲面参数域",
            Self::PlanarProjection(_) => "交线无法生成平面解析 p-curve",
            Self::SubdivisionLimit => "交线参数曲线达到递归上限",
            Self::FaceSplit => "交线闭环面分裂失败",
            Self::DegenerateClosedLoop => "交线闭环在参数域内退化为零面积",
            Self::BoundaryAnchor(_) => "交线开放链端点无法锚定到面边界",
            Self::BoundaryResidualExceeded(_) => "交线开放链端点超出有界边界恢复带",
            Self::UnsupportedBoundaryTopology => "交线开放链当前只支持外环到外环分裂",
            Self::OpenFaceSplit(_) => "交线开放链拓扑面分裂失败",
            Self::BoundaryJoin(_) => "交线开放链边界分量连接失败",
            Self::OpenPartitionDomain { .. } => "交线开放链分区参数域无效",
            Self::DegenerateOpenPartition(_) => "交线开放链产生零测度分区",
            Self::LoopAssignment(_) => "交线闭环孔环归属规划失败",
        };
        match self {
            Self::ClosedEndpointResidualExceeded {
                graph_edge,
                start,
                residual_bits,
                budget_bits,
            } => write!(
                formatter,
                "{message}: 图边 {graph_edge:?} {}残差 {}，预算 {}",
                if *start { "起点" } else { "终点" },
                f32::from_bits(*residual_bits),
                f32::from_bits(*budget_bits)
            ),
            Self::BoundaryAnchor(error) => write!(formatter, "{message}: {error}"),
            Self::ProjectionDiagnostic(diagnostic) => {
                diagnostic::format_projection_diagnostic(formatter, message, diagnostic)
            }
            Self::PlanarProjection(error) => write!(formatter, "{message}: {error}"),
            Self::BoundaryResidualExceeded(diagnostic) => {
                diagnostic::format_boundary_residual(formatter, message, diagnostic)
            }
            Self::OpenFaceSplit(error) => write!(formatter, "{message}: {error}"),
            Self::BoundaryJoin(error) => write!(formatter, "{message}: {error}"),
            Self::OpenPartitionDomain { face, error } => {
                write!(formatter, "{message}: 面 {face:?}: {error}")
            }
            Self::DegenerateOpenPartition(face_id) => {
                write!(formatter, "{message}: 面 {face_id:?}")
            }
            Self::LoopAssignment(error) => write!(formatter, "{message}: {error}"),
            _ => formatter.write_str(message),
        }
    }
}

/// 把闭环交线实体化并事务化分裂指定来源面。
pub fn materialize_closed_component_on_face(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    component: &IntersectionComponent,
    face_ref: IntersectionFaceRef,
    surface: ExactAnalyticSurface,
    captured_inner_loops: &[rcmg_topo::LoopId],
    options: IntersectionMaterializeOptions,
) -> Result<MaterializedFaceSplit, IntersectionMaterializeError> {
    validate_options(options)?;
    if component.kind != IntersectionComponentKind::ClosedLoop {
        return Err(IntersectionMaterializeError::InvalidComponent);
    }
    let chain = build_face_intersection_chain(graph, face_ref, &component.edges)
        .map_err(|_| IntersectionMaterializeError::InvalidComponent)?;
    materialize_closed_face_chain(
        topology,
        graph,
        &chain,
        surface,
        captured_inner_loops,
        options,
    )
}

/// 把一条已分类的面局部闭环实体化并事务化分裂其来源面。
pub fn materialize_closed_face_chain(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    surface: ExactAnalyticSurface,
    captured_inner_loops: &[rcmg_topo::LoopId],
    options: IntersectionMaterializeOptions,
) -> Result<MaterializedFaceSplit, IntersectionMaterializeError> {
    materialize_closed_face_chain_on_face(
        topology,
        graph,
        chain,
        chain.face.face_id,
        surface,
        captured_inner_loops,
        options,
    )
}

/// 在谱系路由指定的后代面上实体化一条闭合交线链。
pub fn materialize_closed_face_chain_on_face(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    target_face: rcmg_topo::FaceId,
    surface: ExactAnalyticSurface,
    captured_inner_loops: &[rcmg_topo::LoopId],
    options: IntersectionMaterializeOptions,
) -> Result<MaterializedFaceSplit, IntersectionMaterializeError> {
    materialize_closed_face_chain_on_face_parameterized(
        topology,
        graph,
        chain,
        target_face,
        FaceParameterization::analytic(surface),
        captured_inner_loops,
        options,
    )
}

pub(crate) fn materialize_closed_face_chain_on_face_parameterized(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    target_face: rcmg_topo::FaceId,
    surface: FaceParameterization<'_>,
    captured_inner_loops: &[rcmg_topo::LoopId],
    options: IntersectionMaterializeOptions,
) -> Result<MaterializedFaceSplit, IntersectionMaterializeError> {
    try_materialize_closed_face_chain_on_face_parameterized(
        topology,
        graph,
        chain,
        target_face,
        surface,
        captured_inner_loops,
        options,
    )?
    .ok_or(IntersectionMaterializeError::DegenerateClosedLoop)
}

pub(crate) fn try_materialize_closed_face_chain_on_face_parameterized(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    target_face: rcmg_topo::FaceId,
    surface: FaceParameterization<'_>,
    captured_inner_loops: &[rcmg_topo::LoopId],
    options: IntersectionMaterializeOptions,
) -> Result<Option<MaterializedFaceSplit>, IntersectionMaterializeError> {
    closed::materialize_closed_face_chain_on_face(
        topology,
        graph,
        chain,
        target_face,
        surface,
        captured_inner_loops,
        options,
    )
}

/// 自动规划孔环归属，并实体化一条面局部闭环。
pub fn materialize_closed_face_chain_auto(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    surface: ExactAnalyticSurface,
    options: IntersectionMaterializeOptions,
) -> Result<MaterializedFaceSplit, IntersectionMaterializeError> {
    materialize_closed_face_chain_on_face_auto(
        topology,
        graph,
        chain,
        chain.face.face_id,
        surface,
        options,
    )
}

/// 自动规划孔环归属，并在谱系路由指定的后代面上实体化闭合链。
pub fn materialize_closed_face_chain_on_face_auto(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    target_face: rcmg_topo::FaceId,
    surface: ExactAnalyticSurface,
    options: IntersectionMaterializeOptions,
) -> Result<MaterializedFaceSplit, IntersectionMaterializeError> {
    materialize_closed_face_chain_on_face_auto_parameterized(
        topology,
        graph,
        chain,
        target_face,
        FaceParameterization::analytic(surface),
        options,
    )
}

pub(crate) fn materialize_closed_face_chain_on_face_auto_parameterized(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    target_face: rcmg_topo::FaceId,
    surface: FaceParameterization<'_>,
    options: IntersectionMaterializeOptions,
) -> Result<MaterializedFaceSplit, IntersectionMaterializeError> {
    try_materialize_closed_face_chain_on_face_auto_parameterized(
        topology,
        graph,
        chain,
        target_face,
        surface,
        options,
    )?
    .ok_or(IntersectionMaterializeError::DegenerateClosedLoop)
}

pub(crate) fn try_materialize_closed_face_chain_on_face_auto_parameterized(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    target_face: rcmg_topo::FaceId,
    surface: FaceParameterization<'_>,
    options: IntersectionMaterializeOptions,
) -> Result<Option<MaterializedFaceSplit>, IntersectionMaterializeError> {
    let captured =
        crate::exact_loop_assignment::plan_closed_chain_inner_loops_on_face_parameterized(
            topology,
            graph,
            chain,
            target_face,
            surface,
            options,
        )
        .map_err(IntersectionMaterializeError::LoopAssignment)?;
    try_materialize_closed_face_chain_on_face_parameterized(
        topology,
        graph,
        chain,
        target_face,
        surface,
        &captured,
        options,
    )
}

fn validate_options(
    options: IntersectionMaterializeOptions,
) -> Result<(), IntersectionMaterializeError> {
    if !options.geometric_tolerance.is_finite()
        || options.geometric_tolerance <= 0.0
        || !options.parameter_tolerance.is_finite()
        || options.parameter_tolerance <= 0.0
        || !options.surface_tolerance.is_finite()
        || options.surface_tolerance <= 0.0
        || options.max_depth == 0
    {
        Err(IntersectionMaterializeError::InvalidOptions)
    } else {
        Ok(())
    }
}
