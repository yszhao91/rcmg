//! B-Rep 布尔的统一能力分派与输入面谱系；不使用网格近似回退。

extern crate alloc;
mod entry;
mod history;
pub use history::{ExactFaceHistory, FaceHistoryError};
mod planar_merge;
pub(crate) mod retained;
pub use entry::{execute_brep_boolean, execute_brep_boolean_preserving_partitions};
pub use retained::ExactBrepBooleanRetained;

use alloc::{collections::BTreeMap, format, string::String, vec, vec::Vec};
use core::fmt;
use rcmg_topo::{BRepTopology, FaceId};

use crate::{
    BooleanOperandSide, ExactAnalyticBooleanPipelineError, ExactAnalyticBooleanPipelineOptions,
    ExactBooleanOperation, ExactSolidAuditOptions, ExactSolidAuditReport,
    MaterializedOperandIntersections, audit_exact_solid, boolean_convex_sets,
    convex_solids_from_brep, exact_compound_boolean::execute_compound_analytic_boolean,
    exact_convex_cell_healing::heal_convex_cell_union, execute_analytic_boolean,
};

/// 一个结果面的原始操作数来源；切分面仍指向切分前的输入面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactBrepFaceSource {
    /// 来源属于目标体还是工具体。
    pub operand: BooleanOperandSide,
    /// 来源操作数中的面标识。
    pub face: FaceId,
}

/// 实际执行的精确算法路径。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactBrepBooleanStrategy {
    /// 显式凸平面单元的半空间布尔。
    ConvexPlanar,
    /// 解析曲面求交、分裂、分类和闭壳重建。
    Analytic,
}

/// 统一精确布尔结果。
#[derive(Debug, Clone)]
pub struct ExactBrepBooleanResult {
    /// 权威结果拓扑；空集也是合法布尔结果。
    pub topology: BRepTopology,
    /// 与结果面索引对应的输入来源集合。
    pub face_sources: Vec<Vec<ExactBrepFaceSource>>,
    /// 同一结果拓扑上的完整未变复制证据；压实同步组合，不授予坐标等价身份。
    pub retained: ExactBrepBooleanRetained,
    /// 本次选用的精确算法，用于诊断而非要求用户选择。
    pub strategy: ExactBrepBooleanStrategy,
    /// 非空实体已经通过的统一商业审计证明；合法空集为 `None`。
    pub audit: Option<ExactSolidAuditReport>,
}

impl ExactBrepBooleanResult {
    /// 按本轮操作数和来源面查询全部后代。迭代器按结果面索引递增，不分配。
    /// 空集表示没有来自该面的结果；有多个后代时调用者不得擅自认领第一项。
    /// 来源面索引只在本轮有效，跨重建须先由原特征的持久名称解出本轮来源。
    pub fn faces_from(&self, source: ExactBrepFaceSource) -> impl Iterator<Item = FaceId> + '_ {
        self.face_sources
            .iter()
            .enumerate()
            .filter_map(move |(i, sources)| sources.contains(&source).then_some(FaceId(i)))
    }
}

/// 精确布尔分派失败；不会把内核失败隐藏成显示网格。
#[derive(Debug, Clone)]
pub enum ExactBrepBooleanError {
    /// 操作数为空、拓扑无效或容差无效。
    InvalidInput(String),
    /// 兼容旧调用方的复合体拒绝诊断；有效实体集合现在会进入分解执行器。
    UnsupportedCompound,
    /// 曲面复合体分解、分量布尔或结果重组失败。
    Compound(String),
    /// 凸平面路径执行或重建失败。
    Convex(String),
    /// 解析曲面路径失败，保留具体内核诊断。
    Analytic(ExactAnalyticBooleanPipelineError),
    /// 候选结果未通过统一压实或商业实体不变量门禁。
    InvalidResult {
        /// 失败所在的稳定处理阶段。
        stage: &'static str,
        /// 可映射到 CLI、UI 与 AI 的具体诊断。
        details: String,
    },
}

impl fmt::Display for ExactBrepBooleanError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(message) => write!(formatter, "精确布尔输入无效: {message}"),
            Self::UnsupportedCompound => formatter.write_str("曲面复合体无法分解为有效实体集合"),
            Self::Compound(message) => write!(formatter, "曲面复合体精确布尔失败: {message}"),
            Self::Convex(message) => write!(formatter, "凸平面精确布尔失败: {message}"),
            Self::Analytic(error) => write!(formatter, "{error}"),
            Self::InvalidResult { stage, details } => {
                write!(formatter, "精确布尔结果在 {stage} 阶段无效: {details}")
            }
        }
    }
}

/// 自动按几何能力选择精确算法，对输入保持事务式只读。
///
/// 凸平面复合体使用半空间算法；其他单实体走解析 B-Rep 总线。
/// 算法执行失败直接返回，不通过另一算法或网格近似掩盖几何错误。
fn execute(
    target: &BRepTopology,
    tool: &BRepTopology,
    operation: ExactBooleanOperation,
    options: ExactAnalyticBooleanPipelineOptions,
    merge_planar: bool,
) -> Result<ExactBrepBooleanResult, ExactBrepBooleanError> {
    let _total = crate::exact_boolean_trace::stage("brep-boolean-total");
    crate::exact_boolean_trace::data(format_args!(
        "brep-input target_faces={} target_edges={} tool_faces={} tool_edges={} tolerance={}",
        target.faces.len(),
        target.edges.len(),
        tool.faces.len(),
        tool.edges.len(),
        options.geometric_tolerance,
    ));
    let validation_trace = crate::exact_boolean_trace::stage("brep-input-validation");
    if !options.geometric_tolerance.is_finite() || options.geometric_tolerance <= 0.0 {
        return Err(ExactBrepBooleanError::InvalidInput(String::from(
            "容差必须是有限正数",
        )));
    }
    for topology in [target, tool] {
        if topology.solids.is_empty() {
            return Err(ExactBrepBooleanError::InvalidInput(String::from(
                "操作数没有实体",
            )));
        }
        topology
            .validate()
            .map_err(|error| ExactBrepBooleanError::InvalidInput(format!("{error:?}")))?;
    }
    drop(validation_trace);
    let tolerance = options.geometric_tolerance;
    let convex_operands = {
        let _trace = crate::exact_boolean_trace::stage("brep-convex-probe");
        (
            convex_solids_from_brep(target, "target", tolerance),
            convex_solids_from_brep(tool, "tool", tolerance),
        )
    };
    if let (Ok(target_cells), Ok(tool_cells)) = convex_operands {
        let _trace = crate::exact_boolean_trace::stage("brep-convex-path");
        let result = boolean_convex_sets(
            target_cells,
            vec![tool_cells],
            operation,
            "boolean",
            tolerance,
        )
        .map_err(|error| ExactBrepBooleanError::Convex(format!("{error}")))?;
        let mut sources = BTreeMap::new();
        for (prefix, operand, topology) in [
            ("target", BooleanOperandSide::Target, target),
            ("tool", BooleanOperandSide::Tool, tool),
        ] {
            for index in 0..topology.faces.len() {
                sources.insert(
                    format!("{prefix}/face/{index}"),
                    ExactBrepFaceSource {
                        operand,
                        face: FaceId(index),
                    },
                );
            }
        }
        let healed = heal_convex_cell_union(&result.solids, tolerance)
            .map_err(|error| ExactBrepBooleanError::Convex(format!("{error}")))?;
        let face_sources = healed
            .face_sources
            .iter()
            .map(|names| {
                names
                    .iter()
                    .filter_map(|name| sources.get(name).copied())
                    .collect()
            })
            .collect();
        return finalize::with_planar_merge(
            ExactBrepBooleanResult {
                topology: healed.topology,
                face_sources,
                retained: ExactBrepBooleanRetained::default(),
                strategy: ExactBrepBooleanStrategy::ConvexPlanar,
                audit: None,
            },
            tolerance,
            merge_planar,
        );
    }
    if target.solids.len() != 1 || tool.solids.len() != 1 {
        let result = {
            let _trace = crate::exact_boolean_trace::stage("brep-compound-execution");
            execute_compound_analytic_boolean(target, tool, operation, options)
                .map_err(ExactBrepBooleanError::Compound)?
        };
        return finalize::with_planar_merge(result, tolerance, merge_planar);
    }
    let execution = {
        let _trace = crate::exact_boolean_trace::stage("brep-analytic-execution");
        execute_analytic_boolean(target, 0, tool, 0, operation, options)
            .map_err(ExactBrepBooleanError::Analytic)?
    };
    let lineage_trace = crate::exact_boolean_trace::stage("brep-source-lineage");
    let pipeline = execution.pipeline;
    let target_sources = expanded_sources(target.faces.len(), &pipeline.target_materialization);
    let tool_sources = expanded_sources(tool.faces.len(), &pipeline.tool_materialization);
    let mut face_sources = vec![Vec::new(); pipeline.topology.faces.len()];
    for (from, to) in &pipeline.face_map {
        let source = if from.0 < target_sources.len() {
            ExactBrepFaceSource {
                operand: BooleanOperandSide::Target,
                face: target_sources[from.0],
            }
        } else {
            ExactBrepFaceSource {
                operand: BooleanOperandSide::Tool,
                face: tool_sources[from.0 - target_sources.len()],
            }
        };
        if !face_sources[to.0].contains(&source) {
            face_sources[to.0].push(source);
        }
    }
    drop(lineage_trace);
    finalize::with_planar_merge(
        ExactBrepBooleanResult {
            retained: pipeline.retained,
            topology: pipeline.topology,
            face_sources,
            strategy: ExactBrepBooleanStrategy::Analytic,
            audit: None,
        },
        tolerance,
        merge_planar,
    )
}

pub(crate) use finalize::finalize_boolean_result;
mod finalize;

pub(crate) fn expanded_sources(
    original_count: usize,
    materialization: &MaterializedOperandIntersections,
) -> Vec<FaceId> {
    let count = materialization
        .lineages
        .iter()
        .flat_map(|lineage| lineage.descendants().iter())
        .fold(original_count, |count, face| count.max(face.0 + 1));
    let mut sources = (0..count).map(FaceId).collect::<Vec<_>>();
    for lineage in &materialization.lineages {
        for descendant in lineage.descendants() {
            sources[descendant.0] = lineage.source_face.face_id;
        }
    }
    sources
}

#[cfg(test)]
#[path = "exact_brep_boolean_tests.rs"]
mod tests;
