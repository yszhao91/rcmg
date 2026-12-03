use alloc::vec::Vec;

use crate::{EdgeId, FaceId, LoopId, ShellId, VertexId};

/// 精确拓扑诊断严重级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactValidationSeverity {
    /// 不阻止模型继续存在，但应由导入修复或用户处理。
    Warning,
    /// 破坏拓扑或实体不变量，禁止作为有效精确体提交。
    Error,
}

/// 精确 B-Rep 中可稳定定位的实体。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactTopologyEntity {
    /// 顶点。
    Vertex(VertexId),
    /// 边。
    Edge(EdgeId),
    /// 环。
    Loop(LoopId),
    /// 面。
    Face(FaceId),
    /// 壳体。
    Shell(ShellId),
    /// 实体数组索引。
    Solid(usize),
    /// p-curve 数组索引。
    PCurve(usize),
    /// 整体模型。
    Model,
}

/// 精确 B-Rep 验证问题类型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactBRepValidationIssueKind {
    /// 验证选项本身非法。
    InvalidOptions,
    /// 元素 ID 与稳定槽位不一致。
    IdSlotMismatch {
        /// 实体在所属稳定槽位数组中应具有的索引。
        expected: usize,
        /// 实体自身 ID 实际记录的槽位索引。
        actual: usize,
    },
    /// 顶点坐标含非有限值。
    NonFiniteVertex,
    /// 顶点容差为负或非有限值。
    InvalidVertexTolerance,
    /// 边引用缺失顶点。
    MissingEdgeVertex(VertexId),
    /// 曲线参数范围不是严格递增有限区间。
    InvalidEdgeParameterRange,
    /// 环没有任何有向边。
    EmptyLoop,
    /// 环引用缺失边。
    MissingLoopEdge(EdgeId),
    /// 相邻有向边端点不连续。
    DisconnectedLoop {
        /// 不连续位置。
        edge_index: usize,
        /// 前一条边的终点。
        expected: VertexId,
        /// 当前边的起点。
        actual: VertexId,
    },
    /// 环末端没有回到起点。
    OpenLoop {
        /// 按有向边顺序得到的环起始顶点。
        start: VertexId,
        /// 最后一条有向边结束后实际到达的顶点。
        end: VertexId,
    },
    /// 面外环或内环角色声明错误。
    LoopRoleMismatch,
    /// 面重复引用同一个边界环。
    DuplicateFaceLoop(LoopId),
    /// 同一环被多个面拥有。
    LoopOwnedByMultipleFaces {
        /// 验证遍历中首次声明拥有该环的面。
        first: FaceId,
        /// 再次声明拥有同一环并形成冲突的面。
        second: FaceId,
    },
    /// 面引用缺失环。
    MissingFaceLoop(LoopId),
    /// 边出现位置缺少必需 p-curve。
    MissingPCurve {
        /// 缺少参数曲线的面边界环。
        loop_id: LoopId,
        /// 缺少参数曲线的有向边在该环中的位置索引。
        edge_index: usize,
    },
    /// p-curve 的面、环、位置或三维边引用无效。
    InvalidPCurveReference,
    /// p-curve 参数域与三维边不一致。
    InvalidPCurveParameterRange,
    /// 同一个面环边位置存在重复 p-curve。
    DuplicatePCurve,
    /// 壳体没有面。
    EmptyShell,
    /// 壳体引用缺失面。
    MissingShellFace(FaceId),
    /// 壳体重复引用面。
    DuplicateShellFace(FaceId),
    /// 同一面被多个壳体拥有。
    FaceOwnedByMultipleShells {
        /// 验证遍历中首次声明拥有该面的壳体。
        first: ShellId,
        /// 再次声明拥有同一面并形成冲突的壳体。
        second: ShellId,
    },
    /// 壳体包含边界边。
    BoundaryEdge(EdgeId),
    /// 壳体中一条边被超过两个面边位置使用。
    NonManifoldEdge {
        /// 产生非流形关联的稳定边身份。
        edge_id: EdgeId,
        /// 该边在当前壳体全部面环中的实际有向使用次数。
        uses: usize,
    },
    /// 顶点周围的面使用分裂成多个扇区或边界分支。
    NonManifoldVertex {
        /// 顶点身份。
        vertex_id: VertexId,
        /// 局部面扇数量。
        fans: usize,
        /// 连接到该顶点的边界边数量。
        boundary_edges: usize,
    },
    /// 两个相邻面沿共享边方向相同。
    InconsistentEdgeOrientation(EdgeId),
    /// 壳体面邻接图不连通。
    DisconnectedShell {
        /// 按共享边建立的面邻接图中实际连通分量数量。
        components: usize,
    },
    /// 壳体 closed 声明与实际边关联不符。
    ShellClosedFlagMismatch {
        /// 壳体数据中持久化的闭合状态声明。
        declared: bool,
        /// 根据边界边及非退化边使用次数计算得到的闭合状态。
        actual: bool,
    },
    /// 闭合可定向流形的 Euler 特征无法对应非负整数属。
    InvalidEulerCharacteristic(i64),
    /// 实体引用缺失壳体。
    MissingSolidShell(ShellId),
    /// 实体引用的壳体实际上不闭合。
    SolidUsesOpenShell(ShellId),
    /// 实体重复引用同一个内壳体。
    DuplicateInnerShell(ShellId),
    /// 实体把外壳同时列为内壳。
    OuterShellRepeatedAsInner(ShellId),
    /// 同一壳体被多个实体拥有。
    ShellOwnedByMultipleSolids {
        /// 验证遍历中首次声明拥有该壳体的实体数组索引。
        first: usize,
        /// 再次声明拥有同一壳体并形成冲突的实体数组索引。
        second: usize,
    },
    /// 元素没有被更高维拓扑引用。
    Orphan,
}

/// 一条带稳定实体定位的精确拓扑诊断。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactBRepValidationIssue {
    /// 严重级别。
    pub severity: ExactValidationSeverity,
    /// 关联实体。
    pub entity: ExactTopologyEntity,
    /// 问题类型和上下文。
    pub kind: ExactBRepValidationIssueKind,
}

/// 单个壳体由实际关联计算出的拓扑摘要。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactShellAnalysis {
    /// 壳体身份。
    pub shell_id: ShellId,
    /// 实际是否无边界且每条非退化边恰有两个使用位置。
    pub closed: bool,
    /// 是否不存在超过两个使用位置的边。
    pub manifold: bool,
    /// 共享边方向是否一致。
    pub orientable: bool,
    /// 面邻接连通分量数量。
    pub connected_components: usize,
    /// 本壳体实际使用的唯一顶点数。
    pub vertices: usize,
    /// 本壳体实际使用的唯一边数。
    pub edges: usize,
    /// 有效面数。
    pub faces: usize,
    /// `V - E + F`。
    pub euler_characteristic: i64,
    /// 闭合、连通、可定向流形的属，否则为 `None`。
    pub genus: Option<usize>,
}

/// 精确 B-Rep 验证策略。
#[derive(Debug, Clone, Copy)]
pub struct ExactBRepValidationOptions {
    /// 参数范围比较容差。
    pub parameter_tolerance: f32,
    /// 是否要求每个面边位置都有 p-curve。
    pub require_pcurves: bool,
    /// 是否将孤立元素提升为错误。
    pub reject_orphans: bool,
    /// 是否允许非流形壳作为警告存在。
    pub allow_nonmanifold: bool,
}

impl Default for ExactBRepValidationOptions {
    fn default() -> Self {
        Self {
            parameter_tolerance: 1.0e-6,
            require_pcurves: true,
            reject_orphans: false,
            allow_nonmanifold: false,
        }
    }
}

/// 精确 B-Rep 完整验证报告。
#[derive(Debug, Clone, Default)]
pub struct ExactBRepValidationReport {
    /// 全部诊断。
    pub issues: Vec<ExactBRepValidationIssue>,
    /// 每个有效壳体的计算摘要。
    pub shells: Vec<ExactShellAnalysis>,
}

impl ExactBRepValidationReport {
    /// 没有错误级诊断时返回真。
    pub fn is_valid(&self) -> bool {
        !self
            .issues
            .iter()
            .any(|issue| issue.severity == ExactValidationSeverity::Error)
    }

    /// 错误数量。
    pub fn error_count(&self) -> usize {
        self.issues
            .iter()
            .filter(|issue| issue.severity == ExactValidationSeverity::Error)
            .count()
    }

    /// 警告数量。
    pub fn warning_count(&self) -> usize {
        self.issues
            .iter()
            .filter(|issue| issue.severity == ExactValidationSeverity::Warning)
            .count()
    }
}

pub(super) fn push(
    report: &mut ExactBRepValidationReport,
    severity: ExactValidationSeverity,
    entity: ExactTopologyEntity,
    kind: ExactBRepValidationIssueKind,
) {
    report.issues.push(ExactBRepValidationIssue {
        severity,
        entity,
        kind,
    });
}
