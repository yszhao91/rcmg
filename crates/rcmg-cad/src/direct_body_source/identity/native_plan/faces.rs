//! 新Face仅从同一真实pcurve/trim读参数；旧原生UV按稳定映射优先保留。
use super::*;
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, SurfaceGeometry};

pub(in crate::direct_body_source) fn include_faces(
    plans: &mut Vec<Draft>,
    topology: &BRepTopology,
    previous: &DirectBodySource,
    preserved: &Preserved,
) -> Result<(), Error> {
    let mut slots = plans
        .iter()
        .enumerate()
        .map(|(at, p)| (native_plane_key(p.plane), at))
        .collect::<BTreeMap<_, _>>();
    let mut vertices = plans
        .iter()
        .map(|p| {
            p.vertices
                .iter()
                .map(|(id, _)| *id)
                .collect::<BTreeSet<_>>()
        })
        .collect::<Vec<_>>();
    let mut edges = plans
        .iter()
        .map(|p| p.edges.iter().map(|(id, _)| *id).collect::<BTreeSet<_>>())
        .collect::<Vec<_>>();
    for p in &topology.pcurves {
        let face = topology.faces.get(p.face_id.0).ok_or(invalid())?;
        let edge = topology.edges.get(p.edge_id.0).ok_or(invalid())?;
        let SurfaceGeometry::Plane(plane) = face.surface else {
            continue;
        };
        if !matches!(edge.curve, CurveGeometry::Line { .. }) {
            continue;
        }
        let xyz = |p: XYZ<f32>| [p.x, p.y, p.z];
        let plane = DirectBodyPlane {
            origin: xyz(plane.origin),
            u_axis: xyz(plane.u_axis),
            v_axis: xyz(plane.v_axis),
        };
        let next = plans.len();
        let at = *slots.entry(native_plane_key(plane)).or_insert_with(|| {
            plans.push(Draft {
                plane,
                vertices: Vec::new(),
                edges: Vec::new(),
            });
            vertices.push(BTreeSet::new());
            edges.push(BTreeSet::new());
            next
        });
        let plan = &mut plans[at];
        if edges[at].insert(p.edge_id) {
            plan.edges.push((p.edge_id, p.curve.clone()));
        }
        for (id, t) in [
            (edge.start_vertex, edge.parameter_range.0),
            (edge.end_vertex, edge.parameter_range.1),
        ] {
            if vertices[at].insert(id) {
                plan.vertices
                    .push((id, p.curve.evaluate(t).map_err(|_| invalid())?));
            }
        }
    }
    // shared-base / sewing原谱系已保同一Vertex ID时，原nativeUV优先，不能让重建pcurve舍入改身份。
    let supports = previous
        .plane_supports
        .iter()
        .flatten()
        .map(|p| (p.id.as_str(), native_plane_key(p.plane)))
        .collect::<BTreeMap<_, _>>();
    let mapped = preserved
        .iter()
        .filter(|((kind, _), _)| *kind == DirectBodyElementKind::Vertex)
        .map(|((_, at), id)| (id.as_str(), VertexId(*at)))
        .collect::<BTreeMap<_, _>>();
    let positions = plans
        .iter()
        .map(|p| {
            p.vertices
                .iter()
                .enumerate()
                .map(|(at, (id, _))| (*id, at))
                .collect::<BTreeMap<_, _>>()
        })
        .collect::<Vec<_>>();
    for row in previous.planar_vertex_parameters.iter().flatten() {
        if let (Some(key), Some(vertex)) = (
            supports.get(row.plane_id.as_str()),
            mapped.get(row.vertex_id.as_str()),
        ) && let Some(&plane) = slots.get(key)
            && let Some(&at) = positions[plane].get(vertex)
        {
            plans[plane].vertices[at].1 = row.uv;
        }
    }
    Ok(())
}
