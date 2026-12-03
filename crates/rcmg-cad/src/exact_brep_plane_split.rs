//! 任意单一解析 B-Rep 实体按无限平面的精确半空间分裂。

mod classification;
mod lineage;
mod plane;

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;

use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, FaceId, PCurveDomainOptions};

use crate::{
    BooleanFragmentDecision, ClassifiedBooleanFragment, ExactFacePairIntersectionOptions,
    ExactIntersectionBuildError, ExactIntersectionWeldError, ExactShellClassifierError,
    ExactShellClassifierOptions, ExactShellNestingError, FaceProbeError, FragmentRebuildError,
    IntersectionMaterializeOptions, IntersectionOperand, OperandIntersectionMaterializeError,
    append_brep, assemble_nested_shells, build_analytic_intersection_set,
    classify_shell_containment, materialize_operand_intersections, probe_analytic_face,
    rebuild_boolean_fragment_shells, weld_materialized_intersections,
};

use classification::{classify_target_fragments, material_cap_faces, prepare_material_shells};
use lineage::{compose_face_map, leaf_faces, solid_faces};
use plane::{finite_plane, retained_empty, retained_whole, unit, validate_input};

/// 平面分裂的统一精度与保留侧选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactBRepPlaneSplitOptions {
    /// 是否保留切分平面的正侧。
    pub keep_positive: bool,
    /// 几何分类与拼接容差。
    pub geometric_tolerance: f32,
    /// 面对求交配置。
    pub face_intersection: ExactFacePairIntersectionOptions,
    /// 交线实体化配置。
    pub materialize: IntersectionMaterializeOptions,
    /// 面片参数域构造配置。
    pub fragment_domain: PCurveDomainOptions,
    /// 结果壳分类配置。
    pub shell_classifier: ExactShellClassifierOptions,
}

impl Default for ExactBRepPlaneSplitOptions {
    fn default() -> Self {
        Self {
            keep_positive: true,
            geometric_tolerance: 1.0e-6,
            face_intersection: ExactFacePairIntersectionOptions::default(),
            materialize: IntersectionMaterializeOptions::default(),
            fragment_domain: PCurveDomainOptions::default(),
            shell_classifier: ExactShellClassifierOptions::default(),
        }
    }
}

/// 分裂后闭合实体、来源面演化和新封盖面。
#[derive(Debug, Clone)]
pub struct ExactBRepPlaneSplitResult {
    /// 操作完成后的 B-Rep 拓扑。
    pub topology: BRepTopology,
    /// 源面到结果面的对应关系。
    pub face_map: Vec<(FaceId, FaceId)>,
    /// 切分产生的封口面标识符。
    pub cap_faces: Vec<FaceId>,
    /// 拓扑是否因操作发生变化。
    pub changed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// 精确 B-Rep 平面切分错误。
pub enum ExactBRepPlaneSplitError {
    /// 输入数据或参数无效。
    InvalidInput,
    /// 当前切分不支持多实体输入。
    MultipleSolidsUnsupported,
    /// 操作未产生有效结果。
    EmptyResult,
    /// 切分平面与已有边界重合。
    CoincidentBoundary,
    /// 切分平面拓扑构造失败。
    PlaneConstruction,
    /// 求交阶段失败。
    Intersection(ExactIntersectionBuildError),
    /// 目标体侧交线实体化失败。
    TargetMaterialize(OperandIntersectionMaterializeError),
    /// 切分平面侧交线实体化失败。
    PlaneMaterialize(OperandIntersectionMaterializeError),
    /// 交线焊接失败。
    Weld(ExactIntersectionWeldError),
    /// 面邻域探测失败。
    Probe(FaceId, FaceProbeError),
    /// 结果壳分类失败。
    ShellClassification(ExactShellClassifierError),
    /// 未能找到封闭切口所需的封口面。
    MissingCap,
    /// 拓扑片段重建失败。
    Rebuild(FragmentRebuildError),
    /// 壳嵌套分析失败。
    Nesting(ExactShellNestingError),
}

impl fmt::Display for ExactBRepPlaneSplitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput => formatter.write_str("解析 B-Rep 平面分裂输入无效"),
            Self::MultipleSolidsUnsupported => {
                formatter.write_str("平面分裂一次只接受一个闭合实体")
            }
            Self::EmptyResult => formatter.write_str("所选半空间没有保留材料"),
            Self::CoincidentBoundary => {
                formatter.write_str("剖切平面与现有边界面重合，无法形成唯一分裂")
            }
            Self::PlaneConstruction => formatter.write_str("有限剖切平面构造失败"),
            Self::Intersection(error) => write!(formatter, "解析剖切交线构图失败: {error}"),
            Self::TargetMaterialize(error) => write!(formatter, "目标面交线物化失败: {error}"),
            Self::PlaneMaterialize(error) => write!(formatter, "封盖平面交线物化失败: {error}"),
            Self::Weld(error) => write!(formatter, "剖切交边焊接失败: {error}"),
            Self::Probe(face, error) => {
                write!(formatter, "分裂面 {:?} 无法建立分类探针: {error}", face)
            }
            Self::ShellClassification(error) => write!(formatter, "剖切闭壳分类失败: {error}"),
            Self::MissingCap => formatter.write_str("剖切交线没有形成有效材料封盖"),
            Self::Rebuild(error) => write!(formatter, "剖切闭壳重建失败: {error}"),
            Self::Nesting(error) => write!(formatter, "剖切实体装配失败: {error}"),
        }
    }
}

impl std::error::Error for ExactBRepPlaneSplitError {}

/// 保留由 `keep_positive` 指定的半空间，并以解析平面封闭全部截面。
pub fn split_exact_brep_solid_by_plane(
    topology: &BRepTopology,
    plane_origin: XYZ<f32>,
    plane_normal: XYZ<f32>,
    mut options: ExactBRepPlaneSplitOptions,
) -> Result<ExactBRepPlaneSplitResult, ExactBRepPlaneSplitError> {
    validate_input(topology, plane_origin, plane_normal, options)?;
    let normal = unit(plane_normal).ok_or(ExactBRepPlaneSplitError::InvalidInput)?;
    let target_faces = solid_faces(topology)?;
    let distances = topology
        .vertices
        .iter()
        .map(|vertex| (vertex.point - plane_origin).dot(normal))
        .collect::<Vec<_>>();
    let minimum = distances.iter().copied().fold(f32::INFINITY, f32::min);
    let maximum = distances.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    if retained_whole(
        minimum,
        maximum,
        options.keep_positive,
        options.geometric_tolerance,
    ) {
        return Ok(identity(topology));
    }
    if retained_empty(
        minimum,
        maximum,
        options.keep_positive,
        options.geometric_tolerance,
    ) {
        return Err(ExactBRepPlaneSplitError::EmptyResult);
    }
    sync_tolerances(&mut options);
    let (mut plane, plane_face) =
        finite_plane(topology, plane_origin, normal, options.geometric_tolerance)?;
    let intersections = build_analytic_intersection_set(
        topology,
        &target_faces,
        &plane,
        &[plane_face],
        options.face_intersection,
    )
    .map_err(ExactBRepPlaneSplitError::Intersection)?;
    if !intersections.coincident_faces.is_empty() {
        return Err(ExactBRepPlaneSplitError::CoincidentBoundary);
    }
    if intersections.graph.edges.is_empty() {
        return Err(ExactBRepPlaneSplitError::MissingCap);
    }
    let prepared_shells = prepare_material_shells(topology, options.shell_classifier)?;
    let mut split_target = topology.clone();
    let target_materialization = materialize_operand_intersections(
        &mut split_target,
        &intersections.graph,
        IntersectionOperand::Target,
        options.materialize,
    )
    .map_err(ExactBRepPlaneSplitError::TargetMaterialize)?;
    let plane_materialization = materialize_operand_intersections(
        &mut plane,
        &intersections.graph,
        IntersectionOperand::Tool(0),
        options.materialize,
    )
    .map_err(ExactBRepPlaneSplitError::PlaneMaterialize)?;
    let target_leaf_faces = leaf_faces(&target_faces, &target_materialization);
    let plane_leaf_faces = leaf_faces(&[plane_face], &plane_materialization);
    let cap_local_faces = material_cap_faces(
        &plane,
        &plane_leaf_faces,
        &plane_materialization,
        &prepared_shells,
        options.fragment_domain,
    )?;
    if cap_local_faces.is_empty() {
        return Err(ExactBRepPlaneSplitError::MissingCap);
    }
    let mut combined = BRepTopology::new();
    let target_append = append_brep(&mut combined, &split_target);
    let plane_append = append_brep(&mut combined, &plane);
    weld_materialized_intersections(
        &mut combined,
        &intersections.graph,
        &target_append,
        &plane_append,
        &target_materialization.edges,
        &plane_materialization.edges,
        options.geometric_tolerance,
    )
    .map_err(ExactBRepPlaneSplitError::Weld)?;
    let mut selections = classify_target_fragments(
        &split_target,
        &target_leaf_faces,
        plane_origin,
        normal,
        options,
    )?
    .into_iter()
    .map(|item| ClassifiedBooleanFragment {
        face_id: target_append.faces[item.face_id.0],
        decision: item.decision,
    })
    .collect::<Vec<_>>();
    let desired_cap_normal = if options.keep_positive {
        normal * -1.0
    } else {
        normal
    };
    for face in &cap_local_faces {
        let probe = probe_analytic_face(&plane, *face, options.fragment_domain)
            .map_err(|error| ExactBRepPlaneSplitError::Probe(*face, error))?;
        selections.push(ClassifiedBooleanFragment {
            face_id: plane_append.faces[face.0],
            decision: if probe.outward_normal.dot(desired_cap_normal) >= 0.0 {
                BooleanFragmentDecision::Keep
            } else {
                BooleanFragmentDecision::KeepReversed
            },
        });
    }
    let rebuilt = rebuild_boolean_fragment_shells(
        &combined,
        &selections,
        options.geometric_tolerance,
    )
        .map_err(ExactBRepPlaneSplitError::Rebuild)?;
    let face_map = compose_face_map(
        &target_faces,
        &target_materialization,
        &target_append.faces,
        &rebuilt.face_map,
    );
    let cap_faces = cap_local_faces
        .iter()
        .flat_map(|face| {
            let combined_face = plane_append.faces[face.0];
            rebuilt
                .face_map
                .iter()
                .filter_map(move |(source, result)| (*source == combined_face).then_some(*result))
        })
        .collect::<Vec<_>>();
    let mut result = rebuilt.topology;
    let containments =
        classify_shell_containment(&result, &rebuilt.shell_ids, options.shell_classifier)
            .map_err(ExactBRepPlaneSplitError::ShellClassification)?;
    assemble_nested_shells(&mut result, &rebuilt.shell_ids, &containments)
        .map_err(ExactBRepPlaneSplitError::Nesting)?;
    Ok(ExactBRepPlaneSplitResult {
        topology: result,
        face_map,
        cap_faces,
        changed: true,
    })
}

fn sync_tolerances(options: &mut ExactBRepPlaneSplitOptions) {
    options.face_intersection.geometric_tolerance = options.geometric_tolerance;
    options.face_intersection.trim.geometric_tolerance = options.geometric_tolerance;
    options.materialize.geometric_tolerance = options.geometric_tolerance;
}

fn identity(topology: &BRepTopology) -> ExactBRepPlaneSplitResult {
    ExactBRepPlaneSplitResult {
        topology: topology.clone(),
        face_map: (0..topology.faces.len())
            .map(|index| (FaceId(index), FaceId(index)))
            .collect(),
        cap_faces: Vec::new(),
        changed: false,
    }
}
