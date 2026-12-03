//! 从同一次旧域/挤出工具构完整相反覆盖证书；未全覆盖不授权跳过扫掠。
use super::super::*;
use super::{Analysis, coverage_error, senses};
use crate::constraints::ParametricCurve;
use crate::direct_body_source::planar_labels;
use rcmg_topo::planar_arrangement::{
    PlanarArrangementCache, PlanarArrangementOptions, PlanarCurveInput, PlanarDiagnosticCode,
    planar_region_boundaries,
};

pub(in crate::direct_body_source::open_pull::repartition) fn analyze(
    decoded: &DecodedDirectBody,
    prepared: &profile::PreparedFace,
    extruded: &crate::ExactExtrudeResult,
    selected: FaceId,
    tolerance: f32,
    context: &crate::direct_body_source::open_pull::eligibility::Context<'_>,
    distance: f32,
) -> Result<Analysis, Error> {
    let budget = Budget::default();
    let input_count = rcmg_topo::exact_brep_entry_count(&decoded.topology)
        .map_err(|_| partition_error(LineError::Budget))?
        .checked_add(
            rcmg_topo::exact_brep_entry_count(&extruded.topology)
                .map_err(|_| partition_error(LineError::Budget))?,
        )
        .ok_or_else(|| partition_error(LineError::Budget))?;
    if input_count > budget.max_source_elements {
        return Err(partition_error(LineError::Budget));
    }

    let data = project::Inputs::new(decoded, prepared, extruded)?;
    let patch = patch::derive(&data, selected, extruded)?;
    let candidates = groups::build(&decoded.topology, extruded, selected)?;
    // 先保留原明确越墙拒绝，不能让某个候选组的端口错误抢在组外阻挡之前。
    context.reject_unpartitioned_obstacles(&extruded.topology, distance, &candidates)?;
    let mut groups = Vec::new();
    let mut sources = BTreeSet::new();
    let mut half_edges = 0usize;
    let mut entries = 0usize;
    let mut affected = BTreeSet::new();
    let mut any_cancelled = false;
    let mut uncovered = false;
    for batch in candidates.into_batches() {
        let groups::Batch { plane, old, swept } = batch;
        if old.is_empty() {
            // 无旧共面域不能获抵消证书；不伪造旧nativeUV，不据此授权安全扫掠。
            uncovered = true;
            continue;
        }
        // 有原面时用原生Frame作为唯一工作Frame，不按新扫掠构造覆盖原UV作者。
        let plane = old
            .first()
            .map_or(plane, |id| match decoded.topology.faces[id.0].surface {
                SurfaceGeometry::Plane(p) => p,
                _ => unreachable!(),
            });
        let projection = project::Projection::new(&data, plane, &old, &swept, tolerance, budget)?;
        sources.extend(projection.uvs.keys().copied());
        if sources.len() > budget.max_plane_edges {
            return Err(partition_error(LineError::Budget));
        }
        let inputs = projection
            .uvs
            .iter()
            .map(|(&source_id, p)| PlanarCurveInput {
                source_id,
                curve: ParametricCurve::Line {
                    start: XYZ::new(p[0][0], p[0][1], 0.),
                    end: XYZ::new(p[1][0], p[1][1], 0.),
                },
            })
            .collect::<Vec<_>>();
        let frame = crate::exact_planar_pcurve::PlanarCoordinates::try_new(plane, tolerance)
            .map_err(Error::PlanarCoordinates)?;
        let cache = PlanarArrangementCache::build_with_connections(
            inputs.clone(),
            PlanarArrangementOptions {
                tolerance: frame
                    .parameter_tolerance()
                    .map_err(Error::PlanarCoordinates)?,
                ..Default::default()
            },
            projection.clone(),
        );
        let graph = cache.arrangement();
        half_edges = half_edges
            .checked_add(graph.half_edges.len())
            .ok_or_else(|| partition_error(LineError::Budget))?;
        entries = entries
            .checked_add(graph.nodes.len())
            .and_then(|n| n.checked_add(graph.half_edges.len()))
            .and_then(|n| n.checked_add(graph.faces.len()))
            .ok_or_else(|| partition_error(LineError::Budget))?;
        if half_edges > budget.max_arrangement_half_edges || entries > budget.max_source_elements {
            return Err(partition_error(LineError::Budget));
        }

        if graph
            .diagnostics
            .iter()
            .any(|d| d.code != PlanarDiagnosticCode::OpenComponent)
        {
            return Err(partition_error(LineError::Arrangement(
                graph.diagnostics.clone(),
            )));
        }
        if graph.half_edges.len() > budget.max_arrangement_half_edges {
            return Err(partition_error(LineError::Budget));
        }
        let boundaries = planar_region_boundaries(&inputs, graph, budget.max_source_elements)
            .map_err(|_| Error::InvalidTopology("重分割净域边界无资格"))?;
        let labels = |slot, topology: &BRepTopology, faces: &[FaceId]| {
            planar_labels::Projection::new(
                topology,
                faces,
                budget.max_source_elements,
                |edge| Ok(data.id(slot, edge)),
                |vertex| projection.uv(slot, vertex),
            )
        };
        let (old_labels, old_signs) =
            labels(0, &decoded.topology, &old).map_err(partition_error)?;
        let (new_labels, new_signs) =
            labels(1, &extruded.topology, &swept).map_err(partition_error)?;
        let old_seeds = old_labels
            .seeds(graph, budget.max_source_elements)
            .map_err(partition_error)?;
        let new_seeds = new_labels
            .seeds(graph, budget.max_source_elements)
            .map_err(partition_error)?;
        let old_senses = senses(&decoded.topology, &old, &old_signs, None)?;
        let new_senses = senses(&extruded.topology, &swept, &new_signs, Some(&patch))?;
        let cells = coverage::plan(
            graph,
            boundaries.len(),
            coverage::Operand {
                walls: &old_seeds.walls,
                seeds: &old_seeds.seeds,
                senses: &old_senses,
            },
            coverage::Operand {
                walls: &new_seeds.walls,
                seeds: &new_seeds.seeds,
                senses: &new_senses,
            },
            budget.max_source_elements,
        )
        .map_err(coverage_error)?;
        any_cancelled |= !cells.cancelled.is_empty();
        let certificate =
            planar_lines::build(&projection, graph, &projection.uvs, budget, tolerance)
                .map_err(partition_error)?;
        let spans = planar_lines::spans(
            &projection,
            graph,
            &projection.uvs,
            &certificate.parameters,
            &certificate.points,
            budget,
            |p| crate::direct_body_source::line::certify_repartition_length(p, tolerance),
        )
        .map_err(partition_error)?;
        affected.extend(cells.cancelled_owners.iter().copied());
        let outer_ccw = old.iter().copied().zip(old_signs).collect();
        groups.push(Group {
            plane,
            old,
            graph: graph.clone(),
            boundaries,
            cells,
            certificate,
            cuts: spans.cuts,
            outer_ccw,
        });
    }
    Ok(Analysis {
        plan: Plan {
            patch,
            groups,
            base: data.base,
            affected,
        },
        uncovered,
        any_cancelled,
    })
}
