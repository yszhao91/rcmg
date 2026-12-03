//! 原完整同侧区域装配与输入检查；只拆职责，不改变正文。
use super::*;
#[allow(clippy::too_many_arguments)]
pub(super) fn execute_analytic_boolean_regions_with_cache(
    target: &BRepTopology,
    target_faces: &[FaceId],
    target_shells: &[ShellId],
    tool: &BRepTopology,
    tool_faces: &[FaceId],
    tool_shells: &[ShellId],
    operation: ExactBooleanOperation,
    mut options: ExactAnalyticBooleanPipelineOptions,
    cache: &mut AnalyticFacePreparationCache,
) -> Result<ExactAnalyticBooleanExecution, ExactAnalyticBooleanPipelineError> {
    options.face_intersection.geometric_tolerance = options.geometric_tolerance;
    options.materialize.geometric_tolerance = options.geometric_tolerance;
    let mut intersections = {
        let _trace = crate::exact_boolean_trace::stage("intersection-build");
        crate::exact_intersection_builder::build_analytic_intersection_set_with_cache(
            target,
            target_faces,
            tool,
            tool_faces,
            options.face_intersection,
            cache,
        )
        .map_err(ExactAnalyticBooleanPipelineError::IntersectionBuild)?
    };
    crate::exact_periodic_intersection::align_circular_seams(
        &mut intersections.graph,
        target,
        tool,
    );
    intersections.graph = {
        let _trace = crate::exact_boolean_trace::stage("intersection-arrangement");
        crate::exact_intersection_arrangement::arrange_intersection_graph(
            &intersections.graph,
            target,
            tool,
            ExactIntersectionTrimOptions {
                geometric_tolerance: options.materialize.geometric_tolerance,
                parameter_tolerance: options.materialize.parameter_tolerance,
                surface_tolerance: options.materialize.surface_tolerance,
                max_depth: options.materialize.max_depth,
            },
        )
        .map_err(ExactAnalyticBooleanPipelineError::IntersectionArrangement)?
    };
    // 两个操作数必须共享同一份完成叶子边界切分的权威交线图。固定点阶段允许
    // 双域认证的整边复用，避免端点相交被误判为“缺少内部切点”。
    let prepared = {
        let _trace = crate::exact_boolean_trace::stage("shared-intersection-refinement");
        crate::exact_shared_intersection_refinement::prepare_shared_intersections(
            target,
            tool,
            &intersections.graph,
            options.materialize,
        )
        .map_err(ExactAnalyticBooleanPipelineError::Materialize)?
    };
    intersections.graph = prepared.graph;
    let pipeline = execute_analytic_boolean_pipeline_with_prepared(
        ExactAnalyticBooleanPipelineRequest {
            target,
            target_solid_index: 0,
            tool,
            tool_solid_index: 0,
            graph: &intersections.graph,
            operation,
            options,
        },
        cache,
        Some((prepared.target, prepared.tool)),
        Some((target_shells, tool_shells)),
    )?;
    Ok(ExactAnalyticBooleanExecution {
        intersections,
        pipeline,
    })
}

pub(super) fn solid_faces(topology: &BRepTopology, solid_index: usize) -> Option<Vec<FaceId>> {
    let solid = topology.solids.get(solid_index)?;
    let outer = topology.shells.get(solid.outer_shell.0)?;
    let mut faces = outer.faces.clone();
    for shell_id in &solid.inner_shells {
        faces.extend_from_slice(&topology.shells.get(shell_id.0)?.faces);
    }
    (!faces.is_empty()).then_some(faces)
}

pub(super) fn solid_shells(topology: &BRepTopology, solid_index: usize) -> Option<Vec<ShellId>> {
    let solid = topology.solids.get(solid_index)?;
    let mut shells = Vec::with_capacity(1 + solid.inner_shells.len());
    shells.push(solid.outer_shell);
    shells.extend_from_slice(&solid.inner_shells);
    shells
        .iter()
        .all(|shell| topology.shells.get(shell.0).is_some())
        .then_some(shells)
}

pub(super) fn all_solid_shells(topology: &BRepTopology) -> Option<Vec<ShellId>> {
    if topology.solids.is_empty() {
        return None;
    }
    let mut shells = Vec::new();
    for index in 0..topology.solids.len() {
        shells.extend(solid_shells(topology, index)?);
    }
    Some(shells)
}

pub(super) fn all_solid_faces(topology: &BRepTopology) -> Option<Vec<FaceId>> {
    let shells = all_solid_shells(topology)?;
    let mut faces = Vec::new();
    for shell in shells {
        faces.extend_from_slice(&topology.shells.get(shell.0)?.faces);
    }
    (!faces.is_empty()).then_some(faces)
}

pub(super) fn prepare_solid_region(
    topology: &BRepTopology,
    solid_index: usize,
    options: crate::ExactShellClassifierOptions,
    cache: &mut AnalyticFacePreparationCache,
) -> Result<PreparedAnalyticRegion, ExactAnalyticBooleanPipelineError> {
    let solid = topology
        .solids
        .get(solid_index)
        .ok_or(ExactAnalyticBooleanPipelineError::InvalidInput)?;
    let mut shell_ids = Vec::with_capacity(1 + solid.inner_shells.len());
    shell_ids.push(solid.outer_shell);
    shell_ids.extend_from_slice(&solid.inner_shells);
    PreparedAnalyticRegion::from_topology_with_cache(topology, &shell_ids, options, cache)
        .map_err(ExactAnalyticBooleanPipelineError::ShellClassification)
}

pub(super) fn prepare_region(
    topology: &BRepTopology,
    shell_ids: &[ShellId],
    options: crate::ExactShellClassifierOptions,
    cache: &mut AnalyticFacePreparationCache,
) -> Result<PreparedAnalyticRegion, ExactAnalyticBooleanPipelineError> {
    PreparedAnalyticRegion::from_topology_with_cache(topology, shell_ids, options, cache)
        .map_err(ExactAnalyticBooleanPipelineError::ShellClassification)
}

pub(super) fn validate_input(
    target: &BRepTopology,
    target_solid_index: usize,
    tool: &BRepTopology,
    tool_solid_index: usize,
    graph: &ExactIntersectionGraph,
    options: ExactAnalyticBooleanPipelineOptions,
) -> Result<(), ExactAnalyticBooleanPipelineError> {
    if target.validate().is_err()
        || tool.validate().is_err()
        || graph.validate().is_err()
        || target.solids.get(target_solid_index).is_none()
        || tool.solids.get(tool_solid_index).is_none()
        || !options.geometric_tolerance.is_finite()
        || options.geometric_tolerance <= 0.0
        || !options.probe_distance.is_finite()
        || options.probe_distance <= options.geometric_tolerance
    {
        Err(ExactAnalyticBooleanPipelineError::InvalidInput)
    } else {
        Ok(())
    }
}
