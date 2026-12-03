//! 整段交线与叶子边界重合失败的稳定结构化诊断。

extern crate alloc;

use alloc::{string::String, vec::Vec};
use rcmg_topo::{EdgeId, FaceId};

use super::ParametricCurve2DKind;
use crate::exact_brep_diagnostics::ExactCurveKind;
use crate::{
    IntersectionEdgeId, IntersectionFaceRef, IntersectionParentEdgeId, IntersectionStrandId,
};

/// 整段边界候选未获得证书的确定性规则。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WholeBoundaryOverlapFailureRule {
    /// 候选参数范围退化，不能建立端点对应。
    MissingEndpointCorrespondence,
    /// 当前参数曲线类型组合没有全区间证明器。
    UnsupportedParameterCurveCombination,
    /// 参数曲线自身不满足结构不变量。
    InvalidParameterCurve,
    /// 来源端点不能被目标参数范围完整覆盖。
    EndpointCoverage,
    /// 逐段映射不是严格单调或存在方向翻转。
    NonMonotonicParameterMapping,
    /// 折线精确残差与自适应偏差上界之和超过参数容差。
    DeviationBudgetExceeded,
    /// 当前三维曲线类型组合没有全区间证明器。
    UnsupportedSpatialCurveCombination,
    /// 三维解析映射不能在完整区间内满足几何容差。
    SpatialCurveMismatch,
    /// 圆弧几何退化或包含非有限参数，不能建立解析基底。
    InvalidCircularArcGeometry,
    /// 请求的圆弧参数区间超出曲线声明区间。
    CircularArcDeclaredRangeMismatch,
    /// 圆心、半径、法向平面或参考相位不满足全区间误差证书。
    CircularArcSupportMismatch,
    /// 源圆弧与边界圆弧的扫角方向无法建立同向或反向映射。
    CircularArcSweepMismatch,
    /// 二维参数曲线映射方向与三维圆弧解析映射方向不一致。
    CircularArcParameterDirectionMismatch,
    /// 圆弧端点相位与扫角长度不能在同一周期提升下覆盖完整区间。
    CircularArcPhaseMismatch,
    /// 参数与三维采样均接近，但既有重合协议未形成完整区间证书。
    ParameterOverlapNotCertified,
}

/// 一条叶子边界候选的参数域、周期、三维与切向诊断。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WholeBoundaryOverlapCandidateDiagnostics {
    /// 权威交线图边。
    pub graph_edge: IntersectionEdgeId,
    /// arrangement 之前的父边。
    pub parent_edge: IntersectionParentEdgeId,
    /// 连续交线身份。
    pub strand_id: IntersectionStrandId,
    /// 人类可读来源名，仅用于诊断。
    pub source_name: String,
    /// 候选叶子面。
    pub leaf_face: FaceId,
    /// 候选 BRep 边。
    pub brep_edge: EdgeId,
    /// 来源 p-curve 类型。
    pub source_kind: ParametricCurve2DKind,
    /// 边界 p-curve 类型。
    pub boundary_kind: ParametricCurve2DKind,
    /// 来源交线在三维空间中的曲线类型。
    pub source_spatial_kind: ExactCurveKind,
    /// 候选 B-Rep 边在三维空间中的曲线类型。
    pub boundary_spatial_kind: ExactCurveKind,
    /// 来源椭圆参数架 `[center.x, center.y, axis_u.x, axis_u.y, axis_v.x, axis_v.y]`。
    pub source_ellipse_frame_bits: Option<[u32; 6]>,
    /// 边界椭圆参数架 `[center.x, center.y, axis_u.x, axis_u.y, axis_v.x, axis_v.y]`。
    pub boundary_ellipse_frame_bits: Option<[u32; 6]>,
    /// 来源参数范围位模式。
    pub source_range_bits: [u32; 2],
    /// 边界参数范围位模式。
    pub boundary_range_bits: [u32; 2],
    /// 曲面 U 周期位模式，零表示非周期。
    pub period_bits: u32,
    /// 中点处边界 U 对齐到来源 U 所用的周期位移。
    pub seam_shift_bits: Option<u32>,
    /// 两个来源端点在边界上的最近参数。
    pub boundary_endpoint_bits: Option<[u32; 2]>,
    /// 仿射端点对应下的最大二维参数残差。
    pub max_parameter_residual_bits: Option<u32>,
    /// 仿射端点对应下的最大三维权威曲线残差。
    pub max_geometric_residual_bits: Option<u32>,
    /// 两条三维采样弦的绝对归一化点积。
    pub tangent_parallelism_bits: Option<u32>,
    /// 来源自适应折线携带的最大偏差上界。
    pub source_max_deviation_bits: Option<u32>,
    /// 边界自适应折线携带的最大偏差上界。
    pub boundary_max_deviation_bits: Option<u32>,
    /// 候选未获证书的确定性规则。
    pub failure_rule: WholeBoundaryOverlapFailureRule,
}

/// 一条局部交线链对全部叶子边界的整段重合尝试。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WholeBoundaryOverlapDiagnostics {
    /// 正在路由的来源操作数面。
    pub source_face: IntersectionFaceRef,
    /// 实际检查过的候选总数，可能大于保留的诊断样本数。
    pub candidate_count: usize,
    /// 按图边、叶子面和 BRep 边稳定顺序记录的候选。
    pub candidates: Vec<WholeBoundaryOverlapCandidateDiagnostics>,
}
