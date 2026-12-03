//! 两个解析 B-Rep 操作数从交线物化到闭壳实体装配的完整布尔事务。

extern crate alloc;
mod regions;
use regions::*;

use alloc::vec::Vec;
use core::fmt;
use rcmg_topo::{BRepTopology, FaceId, PCurveDomainOptions, ShellId};

use crate::{
    AnalyticFacePreparationCache, AnalyticRecognitionError, ClassifiedBooleanFragment,
    ExactAnalyticIntersectionSet, ExactBooleanOperation, ExactFacePairIntersectionOptions,
    ExactIntersectionArrangementError, ExactIntersectionBuildError, ExactIntersectionGraph,
    ExactIntersectionTrimOptions, ExactIntersectionWeldError, ExactShellClassifierError,
    ExactShellClassifierOptions, ExactShellContainment, ExactShellNestingError, ExactSolidAssembly,
    FragmentRebuildError, FragmentSelectionError, IntersectionMaterializeOptions,
    IntersectionOperand, MaterializedOperandIntersections, OperandIntersectionMaterializeError,
    PreparedAnalyticRegion, WeldedIntersectionEdge, append_brep, assemble_nested_shells,
    classify_shell_containment_with_cache, materialize_operand_intersections_with_boundary_reuse,
    rebuild_boolean_fragment_shells,
};

/// 解析 B-Rep 布尔总装选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactAnalyticBooleanPipelineOptions {
    /// 解析面对求交、裁剪和全局构图选项。
    pub face_intersection: ExactFacePairIntersectionOptions,
    /// 交线实体化容差与细分预算。
    pub materialize: IntersectionMaterializeOptions,
    /// 面片内部探针使用的参数域离散选项。
    pub fragment_domain: PCurveDomainOptions,
    /// 闭壳包含关系分类选项。
    pub shell_classifier: ExactShellClassifierOptions,
    /// 面片法向两侧探针距离。
    pub probe_distance: f32,
    /// 解析识别、实体分类和交边焊接容差。
    pub geometric_tolerance: f32,
}

impl Default for ExactAnalyticBooleanPipelineOptions {
    fn default() -> Self {
        Self {
            face_intersection: ExactFacePairIntersectionOptions::default(),
            materialize: IntersectionMaterializeOptions::default(),
            fragment_domain: PCurveDomainOptions::default(),
            shell_classifier: ExactShellClassifierOptions::default(),
            probe_distance: 1.0e-4,
            geometric_tolerance: 1.0e-6,
        }
    }
}

/// 完整解析布尔事务的结果和可追踪中间语义。
#[derive(Debug, Clone)]
pub struct ExactAnalyticBooleanPipelineResult {
    /// 布尔操作类型。
    pub operation: ExactBooleanOperation,
    /// 最终仅含结果边界、闭壳和实体的紧凑拓扑。
    pub topology: BRepTopology,
    /// 目标体交线批量物化记录。
    pub target_materialization: MaterializedOperandIntersections,
    /// 工具体交线批量物化记录。
    pub tool_materialization: MaterializedOperandIntersections,
    /// 双侧交线焊接记录。
    pub welded_edges: Vec<WeldedIntersectionEdge>,
    /// 统一来源拓扑中的全部面片选择决定。
    pub source_selections: Vec<ClassifiedBooleanFragment>,
    /// 统一来源面到最终紧凑结果面的映射。
    pub face_map: Vec<(FaceId, FaceId)>,
    /// 原操作数整行复制到当前结果的证据，非面片来源别名。
    pub retained: crate::exact_brep_boolean::ExactBrepBooleanRetained,
    /// 最终闭壳的严格包含关系。
    pub shell_containments: Vec<ExactShellContainment>,
    /// 非空结果的实体装配记录；空结果为 `None`。
    pub assembly: Option<ExactSolidAssembly>,
}

/// 自动构图并完成总装后的高层解析布尔结果。
#[derive(Debug, Clone)]
pub struct ExactAnalyticBooleanExecution {
    /// 完整交线、切触、重合面对和面对求交语义。
    pub intersections: ExactAnalyticIntersectionSet,
    /// 交线物化、片段分类、闭壳重建和实体装配结果。
    pub pipeline: ExactAnalyticBooleanPipelineResult,
}

/// 完整解析 B-Rep 布尔流水线错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactAnalyticBooleanPipelineError {
    /// 输入选项、实体索引、拓扑或交线图无效。
    InvalidInput,
    /// 操作数解析实体识别失败。
    Recognition(AnalyticRecognitionError),
    /// 操作数不属于当前可证明的解析实体集合。
    UnsupportedAnalyticOperand,
    /// 解析面对求交或全局交线图构建失败。
    IntersectionBuild(ExactIntersectionBuildError),
    /// 同一来源面内的交线 arrangement 失败。
    IntersectionArrangement(ExactIntersectionArrangementError),
    /// 单个操作数交线批量物化失败。
    Materialize(OperandIntersectionMaterializeError),
    /// 目标操作数完成交线物化后不再满足闭壳方向不变量。
    InvalidMaterializedTarget(FragmentRebuildError),
    /// 工具操作数完成交线物化后不再满足闭壳方向不变量。
    InvalidMaterializedTool(FragmentRebuildError),
    /// 双侧交线焊接失败。
    Weld(ExactIntersectionWeldError),
    /// 分裂面片成员关系分类失败。
    FragmentSelection(FragmentSelectionError),
    /// 被选择面片无法重建为闭合流形壳。
    FragmentRebuild {
        /// 闭壳重建的直接错误。
        error: FragmentRebuildError,
        /// 触发失败的完整面片决策，可用于重放与 UI 高亮。
        selections: Vec<ClassifiedBooleanFragment>,
    },
    /// 闭壳包含关系分类失败。
    ShellClassification(ExactShellClassifierError),
    /// 闭壳无法装配为实体和空腔。
    SolidAssembly(ExactShellNestingError),
}

impl fmt::Display for ExactAnalyticBooleanPipelineError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput => formatter.write_str("解析 B-Rep 布尔流水线输入无效"),
            Self::Recognition(error) => write!(formatter, "解析布尔操作数识别失败: {error}"),
            Self::UnsupportedAnalyticOperand => formatter.write_str("操作数不是当前支持的解析实体"),
            Self::IntersectionBuild(error) => write!(formatter, "解析布尔交线图构建失败: {error}"),
            Self::IntersectionArrangement(error) => {
                write!(formatter, "解析布尔交线 arrangement 失败: {error}")
            }
            Self::Materialize(error) => write!(formatter, "解析布尔交线物化失败: {error}"),
            Self::InvalidMaterializedTarget(error) => {
                write!(formatter, "解析布尔目标物化后拓扑无效: {error}")
            }
            Self::InvalidMaterializedTool(error) => {
                write!(formatter, "解析布尔工具物化后拓扑无效: {error}")
            }
            Self::Weld(error) => write!(formatter, "解析布尔交线焊接失败: {error}"),
            Self::FragmentSelection(error) => write!(formatter, "解析布尔面片分类失败: {error}"),
            Self::FragmentRebuild { error, selections } => write!(
                formatter,
                "解析布尔闭壳重建失败: {error}；涉及 {} 个面片决策",
                selections.len()
            ),
            Self::ShellClassification(error) => {
                write!(formatter, "解析布尔壳包含分类失败: {error}")
            }
            Self::SolidAssembly(error) => write!(formatter, "解析布尔实体装配失败: {error}"),
        }
    }
}

/// 自动遍历两个实体的全部边界面并执行完整解析精确布尔。
pub fn execute_analytic_boolean(
    target: &BRepTopology,
    target_solid_index: usize,
    tool: &BRepTopology,
    tool_solid_index: usize,
    operation: ExactBooleanOperation,
    options: ExactAnalyticBooleanPipelineOptions,
) -> Result<ExactAnalyticBooleanExecution, ExactAnalyticBooleanPipelineError> {
    let mut cache = AnalyticFacePreparationCache::default();
    execute_analytic_boolean_with_cache(
        target,
        target_solid_index,
        tool,
        tool_solid_index,
        operation,
        options,
        &mut cache,
    )
}

/// 使用共享面准备缓存执行完整解析精确布尔。
pub fn execute_analytic_boolean_with_cache(
    target: &BRepTopology,
    target_solid_index: usize,
    tool: &BRepTopology,
    tool_solid_index: usize,
    operation: ExactBooleanOperation,
    options: ExactAnalyticBooleanPipelineOptions,
    cache: &mut AnalyticFacePreparationCache,
) -> Result<ExactAnalyticBooleanExecution, ExactAnalyticBooleanPipelineError> {
    let target_faces = solid_faces(target, target_solid_index)
        .ok_or(ExactAnalyticBooleanPipelineError::InvalidInput)?;
    let tool_faces = solid_faces(tool, tool_solid_index)
        .ok_or(ExactAnalyticBooleanPipelineError::InvalidInput)?;
    let target_shells = solid_shells(target, target_solid_index)
        .ok_or(ExactAnalyticBooleanPipelineError::InvalidInput)?;
    let tool_shells = solid_shells(tool, tool_solid_index)
        .ok_or(ExactAnalyticBooleanPipelineError::InvalidInput)?;
    execute_analytic_boolean_regions_with_cache(
        target,
        &target_faces,
        &target_shells,
        tool,
        &tool_faces,
        &tool_shells,
        operation,
        options,
        cache,
    )
}

/// 对同侧互不相交的多壳区域执行一次统一解析布尔事务。
pub(crate) fn execute_analytic_region_boolean_with_cache(
    target: &BRepTopology,
    tool: &BRepTopology,
    operation: ExactBooleanOperation,
    options: ExactAnalyticBooleanPipelineOptions,
    cache: &mut AnalyticFacePreparationCache,
) -> Result<ExactAnalyticBooleanExecution, ExactAnalyticBooleanPipelineError> {
    let target_faces =
        all_solid_faces(target).ok_or(ExactAnalyticBooleanPipelineError::InvalidInput)?;
    let tool_faces =
        all_solid_faces(tool).ok_or(ExactAnalyticBooleanPipelineError::InvalidInput)?;
    let target_shells =
        all_solid_shells(target).ok_or(ExactAnalyticBooleanPipelineError::InvalidInput)?;
    let tool_shells =
        all_solid_shells(tool).ok_or(ExactAnalyticBooleanPipelineError::InvalidInput)?;
    execute_analytic_boolean_regions_with_cache(
        target,
        &target_faces,
        &target_shells,
        tool,
        &tool_faces,
        &tool_shells,
        operation,
        options,
        cache,
    )
}

/// 对两个解析 B-Rep 实体执行完整、事务式的精确布尔总装。
pub fn execute_analytic_boolean_pipeline(
    target: &BRepTopology,
    target_solid_index: usize,
    tool: &BRepTopology,
    tool_solid_index: usize,
    graph: &ExactIntersectionGraph,
    operation: ExactBooleanOperation,
    options: ExactAnalyticBooleanPipelineOptions,
) -> Result<ExactAnalyticBooleanPipelineResult, ExactAnalyticBooleanPipelineError> {
    let mut cache = AnalyticFacePreparationCache::default();
    execute_analytic_boolean_pipeline_with_cache(
        ExactAnalyticBooleanPipelineRequest {
            target,
            target_solid_index,
            tool,
            tool_solid_index,
            graph,
            operation,
            options,
        },
        &mut cache,
    )
}

/// 已构建交线图的解析布尔总装请求。
pub struct ExactAnalyticBooleanPipelineRequest<'a> {
    /// 作为布尔目标的拓扑。
    pub target: &'a BRepTopology,
    /// 目标拓扑中的实体索引。
    pub target_solid_index: usize,
    /// 作为布尔工具的拓扑。
    pub tool: &'a BRepTopology,
    /// 工具拓扑中的实体索引。
    pub tool_solid_index: usize,
    /// 两操作数之间的精确交图。
    pub graph: &'a ExactIntersectionGraph,
    /// 待执行的布尔运算。
    pub operation: ExactBooleanOperation,
    /// 精确解析布尔管线选项。
    pub options: ExactAnalyticBooleanPipelineOptions,
}

/// 使用共享面准备缓存执行解析 B-Rep 布尔总装。
pub fn execute_analytic_boolean_pipeline_with_cache(
    request: ExactAnalyticBooleanPipelineRequest<'_>,
    cache: &mut AnalyticFacePreparationCache,
) -> Result<ExactAnalyticBooleanPipelineResult, ExactAnalyticBooleanPipelineError> {
    execute_analytic_boolean_pipeline_with_prepared(request, cache, None, None)
}

fn execute_analytic_boolean_pipeline_with_prepared(
    request: ExactAnalyticBooleanPipelineRequest<'_>,
    cache: &mut AnalyticFacePreparationCache,
    prepared: Option<(
        crate::exact_shared_intersection_refinement::PreparedOperandIntersections,
        crate::exact_shared_intersection_refinement::PreparedOperandIntersections,
    )>,
    region_shells: Option<(&[ShellId], &[ShellId])>,
) -> Result<ExactAnalyticBooleanPipelineResult, ExactAnalyticBooleanPipelineError> {
    let ExactAnalyticBooleanPipelineRequest {
        target,
        target_solid_index,
        tool,
        tool_solid_index,
        graph,
        operation,
        options,
    } = request;
    validate_input(
        target,
        target_solid_index,
        tool,
        tool_solid_index,
        graph,
        options,
    )?;
    let (target_region, tool_region) = {
        let _trace = crate::exact_boolean_trace::stage("solid-region-prepare");
        match region_shells {
            Some((target_shells, tool_shells)) => (
                prepare_region(target, target_shells, options.shell_classifier, cache)?,
                prepare_region(tool, tool_shells, options.shell_classifier, cache)?,
            ),
            None => (
                prepare_solid_region(target, target_solid_index, options.shell_classifier, cache)?,
                prepare_solid_region(tool, tool_solid_index, options.shell_classifier, cache)?,
            ),
        }
    };

    let (split_target, target_materialization, split_tool, tool_materialization) =
        if let Some((target, tool)) = prepared {
            (
                target.topology,
                target.materialization,
                tool.topology,
                tool.materialization,
            )
        } else {
            let mut split_target = target.clone();
            let target_materialization = {
                let _trace = crate::exact_boolean_trace::stage("target-materialize");
                materialize_operand_intersections_with_boundary_reuse(
                    &mut split_target,
                    graph,
                    IntersectionOperand::Target,
                    options.materialize,
                )
                .map_err(ExactAnalyticBooleanPipelineError::Materialize)?
            };
            let mut split_tool = tool.clone();
            let tool_materialization = {
                let _trace = crate::exact_boolean_trace::stage("tool-materialize");
                materialize_operand_intersections_with_boundary_reuse(
                    &mut split_tool,
                    graph,
                    IntersectionOperand::Tool(0),
                    options.materialize,
                )
                .map_err(ExactAnalyticBooleanPipelineError::Materialize)?
            };
            (
                split_target,
                target_materialization,
                split_tool,
                tool_materialization,
            )
        };
    crate::exact_fragment_connectivity::closed_face_components(&split_target)
        .map_err(ExactAnalyticBooleanPipelineError::InvalidMaterializedTarget)?;
    crate::exact_fragment_connectivity::closed_face_components(&split_tool)
        .map_err(ExactAnalyticBooleanPipelineError::InvalidMaterializedTool)?;

    let mut combined = BRepTopology::new();
    let target_append = append_brep(&mut combined, &split_target);
    let tool_append = append_brep(&mut combined, &split_tool);
    let welded_edges = {
        let _trace = crate::exact_boolean_trace::stage("intersection-weld");
        crate::exact_intersection_weld::weld_materialized_intersections_with_exclusions(
            &mut combined,
            graph,
            &target_append,
            &tool_append,
            &target_materialization.edges,
            &tool_materialization.edges,
            &target_materialization.excluded_edges,
            &tool_materialization.excluded_edges,
            options.geometric_tolerance,
        )
        .map_err(ExactAnalyticBooleanPipelineError::Weld)?
    };

    let source_selections = {
        let _trace = crate::exact_boolean_trace::stage("fragment-classification");
        let mut selections =
            crate::exact_fragment_selection::classify_result_boundary_fragments_with_cache(
                crate::exact_fragment_selection::ResultBoundarySelectionRequest {
                    topology: &combined,
                    target_faces: &target_append.faces,
                    tool_faces: &tool_append.faces,
                    operation,
                    target_solid: &target_region,
                    tool_solid: &tool_region,
                    domain_options: options.fragment_domain,
                    probe_distance: options.probe_distance,
                    tolerance: options.geometric_tolerance,
                },
                cache,
            )
            .map_err(ExactAnalyticBooleanPipelineError::FragmentSelection)?;
        crate::exact_fragment_selection::resolve_coincident_tool_fragment_ownership(
            crate::exact_fragment_selection::CoincidentFragmentOwnershipRequest {
                topology: &combined,
                target_faces: &target_append.faces,
                tool_faces: &tool_append.faces,
                operation,
                target_solid: &target_region,
                domain_options: options.fragment_domain,
                probe_distance: options.probe_distance,
                tolerance: options.geometric_tolerance,
            },
            cache,
            &mut selections,
        )
        .map_err(ExactAnalyticBooleanPipelineError::FragmentSelection)?;
        selections
    };

    if source_selections
        .iter()
        .all(|selection| selection.decision == crate::BooleanFragmentDecision::Discard)
    {
        return Ok(ExactAnalyticBooleanPipelineResult {
            operation,
            topology: BRepTopology::new(),
            target_materialization,
            tool_materialization,
            welded_edges,
            source_selections,
            face_map: Vec::new(),
            retained: Default::default(),
            shell_containments: Vec::new(),
            assembly: None,
        });
    }

    let rebuilt = {
        let _trace = crate::exact_boolean_trace::stage("fragment-shell-rebuild");
        rebuild_boolean_fragment_shells(&combined, &source_selections, options.geometric_tolerance)
            .map_err(|error| ExactAnalyticBooleanPipelineError::FragmentRebuild {
                error,
                selections: source_selections.clone(),
            })?
    };
    let retained = crate::exact_brep_boolean::retained::from_operands(
        [(target, &target_append), (tool, &tool_append)],
        &rebuilt,
    );
    let mut result_topology = rebuilt.topology;
    // 重建后按同一内容键核对面域，不依赖重映射的 ID，仍执行完整壳验证。
    let shell_containments = classify_shell_containment_with_cache(
        &result_topology,
        &rebuilt.shell_ids,
        options.shell_classifier,
        cache,
    )
    .map_err(ExactAnalyticBooleanPipelineError::ShellClassification)?;
    let assembly = assemble_nested_shells(
        &mut result_topology,
        &rebuilt.shell_ids,
        &shell_containments,
    )
    .map_err(ExactAnalyticBooleanPipelineError::SolidAssembly)?;
    Ok(ExactAnalyticBooleanPipelineResult {
        operation,
        topology: result_topology,
        target_materialization,
        tool_materialization,
        welded_edges,
        source_selections,
        face_map: rebuilt.face_map,
        retained,
        shell_containments,
        assembly: Some(assembly),
    })
}
