//! 曲面交线的节点、交边和连通组件拓扑图。

extern crate alloc;

use alloc::{string::String, vec::Vec};
use core::fmt;
use rcmg_core::XYZ;
use rcmg_topo::FaceId;

use crate::{
    ExactIntersectionCurve3, IntersectionParentEdgeId, IntersectionStrandId,
    exact_numeric_tolerance::accumulated_tolerance_budget,
};

/// 交线节点 ID。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IntersectionNodeId(pub usize);

/// 交线边 ID。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IntersectionEdgeId(pub usize);

/// 布尔交线所属的操作数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntersectionOperand {
    /// 目标实体。
    Target,
    /// 指定序号的工具实体。
    Tool(usize),
}

/// 带操作数范围的面引用。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntersectionFaceRef {
    /// 操作数。
    pub operand: IntersectionOperand,
    /// 操作数内部的面 ID。
    pub face_id: FaceId,
}

/// 一个容差合并后的交线节点。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactIntersectionNode {
    /// 节点 ID。
    pub id: IntersectionNodeId,
    /// 三维位置。
    pub point: XYZ<f32>,
    /// 邻接交线边。
    pub edges: Vec<IntersectionEdgeId>,
}

/// 一条经过双面参数域裁剪的解析交线边。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactIntersectionEdge {
    /// 交线边 ID。
    pub id: IntersectionEdgeId,
    /// 起始节点。
    pub start: IntersectionNodeId,
    /// 结束节点。
    pub end: IntersectionNodeId,
    /// 权威解析支撑曲线。
    pub curve: ExactIntersectionCurve3,
    /// 支撑曲线原生参数区间。
    pub parameter_range: (f32, f32),
    /// 几何连续交线的稳定强类型身份。
    pub strand_id: IntersectionStrandId,
    /// arrangement 之前权威父边的稳定强类型身份。
    pub parent_edge: IntersectionParentEdgeId,
    /// 第一张来源面。
    pub first_face: IntersectionFaceRef,
    /// 第二张来源面。
    pub second_face: IntersectionFaceRef,
    /// 稳定来源名称。
    pub source_name: String,
}

/// 交线连通分量的拓扑类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntersectionComponentKind {
    /// 所有节点度数为二的闭环。
    ClosedLoop,
    /// 恰有两个度数为一端点的开放链。
    OpenChain,
    /// 包含度数大于二的交汇节点。
    Junction,
    /// 不满足有效链或环的退化组件。
    Degenerate,
}

/// 一个交线连通分量。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntersectionComponent {
    /// 组件类型。
    pub kind: IntersectionComponentKind,
    /// 组件节点。
    pub nodes: Vec<IntersectionNodeId>,
    /// 组件交边。
    pub edges: Vec<IntersectionEdgeId>,
}

/// 完整曲面交线拓扑图。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactIntersectionGraph {
    /// 图节点。
    pub nodes: Vec<ExactIntersectionNode>,
    /// 图交边。
    pub edges: Vec<ExactIntersectionEdge>,
    /// 节点合并和几何一致性容差。
    pub tolerance: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct IntersectionGraphValidationFailure {
    pub edge: IntersectionEdgeId,
    pub error: IntersectionGraphError,
}

impl ExactIntersectionGraph {
    /// 创建空交线图。
    pub fn new(tolerance: f32) -> Result<Self, IntersectionGraphError> {
        if !tolerance.is_finite() || tolerance <= 0.0 {
            return Err(IntersectionGraphError::InvalidTolerance);
        }
        Ok(Self {
            nodes: Vec::new(),
            edges: Vec::new(),
            tolerance,
        })
    }

    /// 添加一段解析交线，并按容差复用已有端点。
    pub fn add_segment(
        &mut self,
        curve: ExactIntersectionCurve3,
        parameter_range: (f32, f32),
        first_face: IntersectionFaceRef,
        second_face: IntersectionFaceRef,
        source_name: String,
    ) -> Result<IntersectionEdgeId, IntersectionGraphError> {
        if !parameter_range.0.is_finite()
            || !parameter_range.1.is_finite()
            || parameter_range.0 == parameter_range.1
            || source_name.trim().is_empty()
        {
            return Err(IntersectionGraphError::InvalidSegment);
        }
        let start_point = graph_curve_point(&curve, parameter_range.0);
        let start = self.node(start_point);
        let closed_periodic = periodic_closed(&curve, parameter_range, self.tolerance);
        // 整周期曲线具有同一个拓扑端点，不得让半径放大后的三角函数舍入决定闭合性。
        let end = if closed_periodic {
            start
        } else {
            self.node(graph_curve_point(&curve, parameter_range.1))
        };
        if start == end && !closed_periodic {
            return Err(IntersectionGraphError::DegenerateSegment);
        }
        if let Some(edge) = self.edges.iter().find(|edge| {
            equivalent_segment(
                edge,
                &curve,
                parameter_range,
                [start, end],
                [first_face, second_face],
                self.tolerance,
            )
        }) {
            // 面面对遍历、周期缝对齐和数值种子可能发现同一条几何交线。
            // 图插入是幂等操作：复用已有边，而不是把合法冗余发现升级为失败。
            return Ok(edge.id);
        }
        let id = IntersectionEdgeId(self.edges.len());
        self.edges.push(ExactIntersectionEdge {
            id,
            start,
            end,
            curve,
            parameter_range,
            strand_id: IntersectionStrandId(id.0),
            parent_edge: IntersectionParentEdgeId(id.0),
            first_face,
            second_face,
            source_name,
        });
        self.nodes[start.0].edges.push(id);
        self.nodes[end.0].edges.push(id);
        Ok(id)
    }

    /// 添加 arrangement 子边，并显式继承父边与连续 strand 身份。
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn add_segment_with_lineage(
        &mut self,
        curve: ExactIntersectionCurve3,
        parameter_range: (f32, f32),
        first_face: IntersectionFaceRef,
        second_face: IntersectionFaceRef,
        source_name: String,
        strand_id: IntersectionStrandId,
        parent_edge: IntersectionParentEdgeId,
    ) -> Result<IntersectionEdgeId, IntersectionGraphError> {
        let previous_count = self.edges.len();
        let id = self.add_segment(
            curve,
            parameter_range,
            first_face,
            second_face,
            source_name,
        )?;
        let edge = &mut self.edges[id.0];
        if id.0 < previous_count {
            if edge.strand_id != strand_id || edge.parent_edge != parent_edge {
                return Err(IntersectionGraphError::LineageConflict);
            }
        } else {
            edge.strand_id = strand_id;
            edge.parent_edge = parent_edge;
        }
        Ok(id)
    }

    /// 判断开放子边的两个端点是否会被当前图解析为同一拓扑节点。
    ///
    /// 图重建必须在插入前过滤这种由已有节点容差簇吸收的伪边；仅比较两个几何
    /// 端点本身不足以覆盖二者分别命中同一既有节点的情况。
    pub(crate) fn open_segment_would_collapse(
        &self,
        curve: &ExactIntersectionCurve3,
        parameter_range: (f32, f32),
    ) -> bool {
        if periodic_closed(curve, parameter_range, self.tolerance) {
            return false;
        }
        let start = graph_curve_point(curve, parameter_range.0);
        let end = graph_curve_point(curve, parameter_range.1);
        let matching = |point| {
            self.nodes
                .iter()
                .find(|node| same_graph_point(node.point, point, self.tolerance))
                .map(|node| node.id)
        };
        match (matching(start), matching(end)) {
            (Some(first), Some(second)) => first == second,
            (None, None) => same_graph_point(start, end, self.tolerance),
            _ => false,
        }
    }

    /// 验证全部 ID、邻接关系和端点几何一致性。
    pub fn validate(&self) -> Result<(), IntersectionGraphError> {
        self.validate_detailed().map_err(|failure| failure.error)
    }

    pub(crate) fn validate_detailed(
        &self,
    ) -> Result<(), IntersectionGraphValidationFailure> {
        for edge in &self.edges {
            let start = self
                .nodes
                .get(edge.start.0)
                .ok_or(IntersectionGraphValidationFailure {
                    edge: edge.id,
                    error: IntersectionGraphError::InvalidReference,
                })?;
            let end = self
                .nodes
                .get(edge.end.0)
                .ok_or(IntersectionGraphValidationFailure {
                    edge: edge.id,
                    error: IntersectionGraphError::InvalidReference,
                })?;
            // 整周期曲线的端点由周期身份定义，避免 2π 的 f32 舍入制造假开口。
            let closed = edge.start == edge.end
                && periodic_closed(&edge.curve, edge.parameter_range, self.tolerance);
            let end_parameter = if closed {
                edge.parameter_range.0
            } else {
                edge.parameter_range.1
            };
            if !start.edges.contains(&edge.id)
                || !end.edges.contains(&edge.id)
                || !same_graph_point(
                    graph_curve_point(&edge.curve, edge.parameter_range.0),
                    start.point,
                    self.tolerance,
                )
                || !same_graph_point(
                    graph_curve_point(&edge.curve, end_parameter),
                    end.point,
                    self.tolerance,
                )
            {
                return Err(IntersectionGraphValidationFailure {
                    edge: edge.id,
                    error: IntersectionGraphError::InvalidReference,
                });
            }
            for previous in &self.edges[..edge.id.0] {
                if previous.parent_edge == edge.parent_edge
                    && (previous.strand_id != edge.strand_id
                        || previous.first_face != edge.first_face
                        || previous.second_face != edge.second_face)
                {
                    return Err(IntersectionGraphValidationFailure {
                        edge: edge.id,
                        error: IntersectionGraphError::LineageConflict,
                    });
                }
            }
        }
        for node in &self.nodes {
            if let Some(edge_id) = node.edges.iter().find(|edge_id| {
                self.edges
                    .get(edge_id.0)
                    .is_none_or(|edge| edge.start != node.id && edge.end != node.id)
            }) {
                return Err(IntersectionGraphValidationFailure {
                    edge: *edge_id,
                    error: IntersectionGraphError::InvalidReference,
                });
            }
        }
        Ok(())
    }

    /// 提取交线图的全部连通分量。
    pub fn components(&self) -> Result<Vec<IntersectionComponent>, IntersectionGraphError> {
        self.validate()?;
        let mut visited = alloc::vec![false; self.edges.len()];
        let mut result = Vec::new();
        for seed in 0..self.edges.len() {
            if visited[seed] {
                continue;
            }
            let mut pending = alloc::vec![IntersectionEdgeId(seed)];
            let mut edges = Vec::new();
            let mut nodes = Vec::new();
            while let Some(edge_id) = pending.pop() {
                if visited[edge_id.0] {
                    continue;
                }
                visited[edge_id.0] = true;
                edges.push(edge_id);
                let edge = &self.edges[edge_id.0];
                for node_id in [edge.start, edge.end] {
                    if !nodes.contains(&node_id) {
                        nodes.push(node_id);
                    }
                    pending.extend(self.nodes[node_id.0].edges.iter().copied());
                }
            }
            let degrees = nodes
                .iter()
                .map(|node_id| {
                    self.nodes[node_id.0]
                        .edges
                        .iter()
                        .filter(|edge_id| edges.contains(edge_id))
                        .count()
                })
                .collect::<Vec<_>>();
            let endpoints = degrees.iter().filter(|degree| **degree == 1).count();
            let kind = if degrees.iter().any(|degree| *degree > 2) {
                IntersectionComponentKind::Junction
            } else if endpoints == 0 && degrees.iter().all(|degree| *degree == 2) {
                IntersectionComponentKind::ClosedLoop
            } else if endpoints == 2 && degrees.iter().all(|degree| *degree == 1 || *degree == 2) {
                IntersectionComponentKind::OpenChain
            } else {
                IntersectionComponentKind::Degenerate
            };
            result.push(IntersectionComponent { kind, nodes, edges });
        }
        Ok(result)
    }

    fn node(&mut self, point: XYZ<f32>) -> IntersectionNodeId {
        if let Some(node) = self
            .nodes
            .iter()
            .find(|node| same_graph_point(node.point, point, self.tolerance))
        {
            node.id
        } else {
            let id = IntersectionNodeId(self.nodes.len());
            self.nodes.push(ExactIntersectionNode {
                id,
                point,
                edges: Vec::new(),
            });
            id
        }
    }
}

/// 节点同一性同时覆盖显式建模容差与坐标量级上的有限精度尾差。
fn same_graph_point(first: XYZ<f32>, second: XYZ<f32>, tolerance: f32) -> bool {
    accumulated_tolerance_budget(0.0, tolerance, first, second)
        .is_some_and(|budget| (first - second).length() <= budget)
}

pub(crate) fn periodic_closed(
    curve: &ExactIntersectionCurve3,
    parameter_range: (f32, f32),
    _tolerance: f32,
) -> bool {
    match curve {
        ExactIntersectionCurve3::Circle(_) | ExactIntersectionCurve3::Ellipse(_) => {
            let span = (parameter_range.1 - parameter_range.0).abs();
            let turns = (span / core::f32::consts::TAU).round();
            turns >= 1.0
                && crate::exact_numeric_tolerance::same_parameter_ulp(
                    span,
                    turns * core::f32::consts::TAU,
                    4,
                )
        }
        ExactIntersectionCurve3::Spline(spline) => {
            let native = spline.parameter_range();
            spline.is_closed()
                && crate::exact_numeric_tolerance::same_parameter_ulp(
                    parameter_range.0,
                    native.0,
                    4,
                )
                && crate::exact_numeric_tolerance::same_parameter_ulp(
                    parameter_range.1,
                    native.1,
                    4,
                )
        }
        ExactIntersectionCurve3::Line(_) => false,
    }
}

fn graph_curve_point(curve: &ExactIntersectionCurve3, parameter: f32) -> XYZ<f32> {
    match curve {
        ExactIntersectionCurve3::Circle(_) | ExactIntersectionCurve3::Ellipse(_) => {
            curve.evaluate(parameter.rem_euclid(core::f32::consts::TAU))
        }
        ExactIntersectionCurve3::Line(_) | ExactIntersectionCurve3::Spline(_) => {
            curve.evaluate(parameter)
        }
    }
}

fn equivalent_segment(
    edge: &ExactIntersectionEdge,
    curve: &ExactIntersectionCurve3,
    parameter_range: (f32, f32),
    nodes: [IntersectionNodeId; 2],
    faces: [IntersectionFaceRef; 2],
    tolerance: f32,
) -> bool {
    let same_faces = (edge.first_face == faces[0] && edge.second_face == faces[1])
        || (edge.first_face == faces[1] && edge.second_face == faces[0]);
    if !same_faces {
        return false;
    }
    let direct = edge.start == nodes[0] && edge.end == nodes[1];
    let reversed = edge.start == nodes[1] && edge.end == nodes[0];
    (direct && sampled_segment_match(edge, curve, parameter_range, false, tolerance))
        || (reversed && sampled_segment_match(edge, curve, parameter_range, true, tolerance))
}

fn sampled_segment_match(
    edge: &ExactIntersectionEdge,
    curve: &ExactIntersectionCurve3,
    parameter_range: (f32, f32),
    reversed: bool,
    tolerance: f32,
) -> bool {
    [0.0_f32, 0.25, 0.5, 0.75, 1.0]
        .into_iter()
        .all(|fraction| {
            let candidate_parameter =
                parameter_range.0 + (parameter_range.1 - parameter_range.0) * fraction;
            let existing_fraction = if reversed { 1.0 - fraction } else { fraction };
            let existing_parameter = edge.parameter_range.0
                + (edge.parameter_range.1 - edge.parameter_range.0) * existing_fraction;
            (graph_curve_point(curve, candidate_parameter)
                - graph_curve_point(&edge.curve, existing_parameter))
            .length()
                <= tolerance
        })
}

/// 交线图错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntersectionGraphError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 参数区间或来源名称无效。
    InvalidSegment,
    /// 交线段两端在容差内合并为同一节点。
    DegenerateSegment,
    /// 图 ID、邻接关系或端点几何不一致。
    InvalidReference,
    /// 同一父边的子边具有冲突 strand 或 face-pair 来源。
    LineageConflict,
}

impl fmt::Display for IntersectionGraphError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidTolerance => "交线图容差必须是有限正数",
            Self::InvalidSegment => "交线图参数区间或来源名称无效",
            Self::DegenerateSegment => "交线段在容差内退化",
            Self::InvalidReference => "交线图引用或端点几何不一致",
            Self::LineageConflict => "交线图父边、strand 或 face-pair 谱系冲突",
        };
        formatter.write_str(message)
    }
}
