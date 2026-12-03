//! 获证净cell投影为真实EdgeUse/native Frame；只调用原Region装配。
use super::*;
use crate::exact_planar_pcurve::{PlanarCoordinates, project_planar_curve};
use rcmg_topo::{
    FaceSplitOccurrence, OrientedEdge, PlanarBRepRegion, PlanarBRepRegionAssembly,
    PlanarBRepRegionFrame, assemble_planar_brep_regions_with_frames_in_place,
};
pub(super) fn group(
    topology: &mut BRepTopology,
    g: &Group,
    mappings: &BTreeMap<EdgeId, Vec<EdgeId>>,
    tolerance: f32,
) -> Result<PlanarBRepRegionAssembly, Error> {
    let atoms = planar_lines::native_atoms(&g.graph, mappings, &BTreeMap::new())
        .map_err(partition_error)?;
    let mut regions = Vec::new();
    let mut frames = Vec::new();
    for cell in &g.cells.retained {
        let owner = &topology.faces[cell.source.0];
        let SurfaceGeometry::Plane(plane) = owner.surface else {
            return Err(Error::UnsupportedGeometry("重分割owner不是Plane"));
        };
        let raw_ccw = *g
            .outer_ccw
            .get(&cell.source)
            .ok_or(Error::InvalidTopology("原环方向证书缺失"))?;
        let positive = raw_ccw ^ (owner.orientation == FaceOrientation::Reversed);
        if cell.sense
            != if positive {
                coverage::Sense::Positive
            } else {
                coverage::Sense::Negative
            }
        {
            return Err(Error::InvalidTopology("发布owner有向材料证书改变"));
        }
        let frame =
            PlanarCoordinates::try_new(plane, tolerance).map_err(Error::PlanarCoordinates)?;
        frame.frame_map(g.plane).map_err(Error::PlanarCoordinates)?;
        let occurrence = |half: usize| {
            let h = &g.graph.half_edges[half];
            let id = *atoms
                .get(&planar_lines::span_key(
                    h.source_id,
                    h.parameter_start.min(h.parameter_end),
                    h.parameter_start.max(h.parameter_end),
                ))
                .ok_or_else(|| partition_error(LineError::UncertifiedJunction))?;
            from_edge(
                topology,
                cell.source,
                id,
                h.parameter_start < h.parameter_end,
                plane,
                tolerance,
            )
        };
        let boundary = &g.boundaries[cell.region];
        let mut region = PlanarBRepRegion {
            outer: boundary
                .outer
                .iter()
                .map(|&h| occurrence(h))
                .collect::<Result<_, _>>()?,
            inner: boundary
                .inner
                .iter()
                .map(|r| {
                    r.iter()
                        .map(|&h| occurrence(h))
                        .collect::<Result<Vec<_>, Error>>()
                })
                .collect::<Result<_, _>>()?,
        };
        // 原owner在同一获证工作Frame的环方向；不重投旧World点猜author UV。
        if !*g
            .outer_ccw
            .get(&cell.source)
            .ok_or(Error::InvalidTopology("原环方向证书缺失"))?
        {
            crate::direct_body_source::planar_labels::reverse_region(&mut region);
        }
        frames.push(PlanarBRepRegionFrame {
            plane,
            orientation: owner.orientation,
        });
        regions.push(region);
    }
    assemble_planar_brep_regions_with_frames_in_place(
        topology,
        &g.old,
        &regions,
        &frames,
        Budget::default().max_source_elements,
        tolerance,
    )
    .map_err(|e| partition_error(LineError::RegionAssembly(e)))
}
pub(super) fn cap(
    topology: &mut BRepTopology,
    extruded: &crate::ExactExtrudeResult,
    offset: usize,
    mappings: &BTreeMap<EdgeId, Vec<EdgeId>>,
    patch: &patch::Orientation,
    tolerance: f32,
) -> Result<PlanarBRepRegionAssembly, Error> {
    let tool = &extruded.topology;
    let face = extruded
        .regions
        .first()
        .ok_or(Error::InvalidTopology("patch top Face缺来源"))?
        .top_face;
    let f = &tool.faces[face.0];
    let SurfaceGeometry::Plane(plane) = f.surface else {
        return Err(Error::UnsupportedGeometry("挤出顶盖不是Plane"));
    };
    let ring = |id: LoopId| {
        let mut result = Vec::new();
        for u in &tool.loops[id.0].edges {
            let curve = tool
                .pcurves
                .iter()
                .find(|p| p.face_id == face && p.edge_id == u.edge_id)
                .ok_or(Error::InvalidTopology("顶盖缺原pcurve"))?;
            let source = EdgeId(offset + u.edge_id.0);
            let mut edges = mappings
                .get(&source)
                .cloned()
                .unwrap_or_else(|| vec![source]);
            if u.orientation == rcmg_topo::EdgeOrientation::Reversed {
                edges.reverse();
            }
            for edge in edges {
                result.push(FaceSplitOccurrence {
                    edge: OrientedEdge {
                        edge_id: edge,
                        orientation: u.orientation,
                    },
                    pcurve: curve.curve.clone(),
                    parameter_range: topology.edges[edge.0].parameter_range,
                });
            }
        }
        Ok::<_, Error>(result)
    };
    let region = PlanarBRepRegion {
        outer: ring(f.outer_loop)?,
        inner: f
            .inner_loops
            .iter()
            .map(|&id| ring(id))
            .collect::<Result<_, _>>()?,
    };
    // cap已移动到新Plane；旧selected不是同Plane reuse候选，父子关系只来自Extrude谱系。
    assemble_planar_brep_regions_with_frames_in_place(
        topology,
        &[],
        &[region],
        &[PlanarBRepRegionFrame {
            plane,
            orientation: patch.face(f.orientation),
        }],
        Budget::default().max_source_elements,
        tolerance,
    )
    .map_err(|e| partition_error(LineError::RegionAssembly(e)))
}
pub(super) fn from_edge(
    t: &BRepTopology,
    owner: FaceId,
    id: EdgeId,
    forward: bool,
    plane: PlaneSurface<f32>,
    tolerance: f32,
) -> Result<FaceSplitOccurrence, Error> {
    let e = &t.edges[id.0];
    let curve = if let Some(p) = t
        .pcurves
        .iter()
        .find(|p| p.face_id == owner && p.edge_id == id)
    {
        p.curve.clone()
    } else {
        project_planar_curve(&e.curve, e.parameter_range, plane, tolerance)
            .map_err(Error::PlanarCoordinates)?
    };
    Ok(FaceSplitOccurrence {
        edge: if forward {
            OrientedEdge::forward(id)
        } else {
            OrientedEdge::reversed(id)
        },
        pcurve: curve,
        parameter_range: e.parameter_range,
    })
}
