//! 凸平面实体剖视后的精确半空间保留和拓扑边回溯。

use alloc::vec::Vec;

use rcmg_core::XYZ;
use rcmg_topo::{BRepEdge, BRepTopology, CurveGeometry, EdgeId};

use crate::{
    ConvexBRepError, ExactPlane, append_brep, brep_from_convex_solid,
    convex_solids_from_brep, split_convex_solid,
};

use super::{DrawingSectionError, DrawingSectionOptions};
use crate::drawing::{
    DrawingLineSource, DrawingProjectedEdge, DrawingProjectionHalfSpace,
    DrawingProjectionOptions, project_orthographic_half_space_view,
    project_orthographic_view,
};

pub(super) fn project_retained_geometry(
    topology: &BRepTopology,
    options: DrawingSectionOptions,
) -> Result<Vec<DrawingProjectedEdge>, DrawingSectionError> {
    let solids = match convex_solids_from_brep(topology, "drawing-section", options.geometric_tolerance) {
        Ok(solids) => solids,
        Err(ConvexBRepError::UnsupportedFace { .. } | ConvexBRepError::UnsupportedShell) => {
            return project_general_retained(topology, options);
        }
        Err(error) => return Err(DrawingSectionError::ConvexInput(error)),
    };
    if solids.is_empty() { return project_general_retained(topology, options) }
    let normal = options.normal.normalize();
    let splitter = ExactPlane {
        origin: options.origin,
        normal,
        offset: normal.dot(options.origin),
    };
    let mut retained = BRepTopology::new();
    let mut original_sources = Vec::<Option<EdgeId>>::new();
    for solid in solids {
        let split = split_convex_solid(
            &solid,
            splitter,
            "drawing-section/cap",
            options.geometric_tolerance,
        ).map_err(DrawingSectionError::ConvexSplit)?;
        let selected = if options.keep_positive { split.positive } else { split.negative };
        let Some(selected) = selected else { continue };
        let rebuilt = brep_from_convex_solid(&selected, options.geometric_tolerance)
            .map_err(DrawingSectionError::ConvexRebuild)?;
        let local_sources = rebuilt.topology.edges.iter().map(|edge| {
            find_original_edge(topology, &rebuilt.topology, edge, options.geometric_tolerance)
        }).collect::<Vec<_>>();
        let appended = append_brep(&mut retained, &rebuilt.topology);
        original_sources.resize(retained.edges.len(), None);
        for (local_index, global_id) in appended.edges.iter().enumerate() {
            original_sources[global_id.0] = local_sources[local_index];
        }
    }
    if retained.edges.is_empty() {
        return Ok(Vec::new());
    }
    let projected = project_orthographic_view(&retained, DrawingProjectionOptions {
        view_direction: options.normal,
        up_direction: options.up_direction,
        scale: options.scale,
        chord_tolerance: options.chord_tolerance,
        depth_tolerance: options.geometric_tolerance,
        include_hidden: options.include_hidden,
    }).map_err(DrawingSectionError::RetainedProjection)?;
    let edges = projected.edges.into_iter().filter_map(|mut edge| {
        let DrawingLineSource::TopologyEdge(local_id) = &edge.source else { return None };
        let source = original_sources.get(local_id.0).copied().flatten()?;
        edge.source = DrawingLineSource::TopologyEdge(source);
        Some(edge)
    }).collect();
    Ok(edges)
}

fn project_general_retained(
    topology: &BRepTopology,
    options: DrawingSectionOptions,
) -> Result<Vec<DrawingProjectedEdge>, DrawingSectionError> {
    project_orthographic_half_space_view(
        topology,
        projection_options(options),
        DrawingProjectionHalfSpace {
            origin: options.origin,
            normal: options.normal,
            keep_positive: options.keep_positive,
        },
    ).map(|view| view.edges).map_err(DrawingSectionError::RetainedProjection)
}

fn projection_options(options: DrawingSectionOptions) -> DrawingProjectionOptions {
    DrawingProjectionOptions {
        view_direction: options.normal,
        up_direction: options.up_direction,
        scale: options.scale,
        chord_tolerance: options.chord_tolerance,
        depth_tolerance: options.geometric_tolerance,
        include_hidden: options.include_hidden,
    }
}

fn find_original_edge(
    original: &BRepTopology,
    rebuilt: &BRepTopology,
    rebuilt_edge: &BRepEdge,
    tolerance: f32,
) -> Option<EdgeId> {
    let start = rebuilt.vertices.get(rebuilt_edge.start_vertex.0)?.point;
    let end = rebuilt.vertices.get(rebuilt_edge.end_vertex.0)?.point;
    original.edges.iter().find_map(|edge| {
        let CurveGeometry::Line { start: source_start, end: source_end } = &edge.curve else {
            return None;
        };
        (point_on_segment(start, *source_start, *source_end, tolerance)
            && point_on_segment(end, *source_start, *source_end, tolerance))
            .then_some(edge.id)
    })
}

fn point_on_segment(point: XYZ<f32>, start: XYZ<f32>, end: XYZ<f32>, tolerance: f32) -> bool {
    let direction = end - start;
    let length_squared = direction.dot(direction);
    if length_squared <= tolerance * tolerance {
        return (point - start).length() <= tolerance;
    }
    let parameter = (point - start).dot(direction) / length_squared;
    if parameter < -tolerance || parameter > 1.0 + tolerance {
        return false;
    }
    let closest = start + direction * parameter.clamp(0.0, 1.0);
    (point - closest).length() <= tolerance
}
