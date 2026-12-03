//! 不经待测删边器的独立格网/原生曲线作者；整数坐标提供面积oracle。
use super::*;
use alloc::collections::BTreeMap;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{BRepTopology, CurveGeometry, FaceId, OrientedEdge, SurfaceGeometry, VertexId};

pub(super) fn grid(w: usize, h: usize, skip: Option<(usize, usize)>) -> DirectBodySource {
    let mut t = BRepTopology::new();
    let mut points = BTreeMap::new();
    let mut edges = BTreeMap::new();
    let shell = t.add_shell(false);
    for y in 0..h {
        for x in 0..w {
            if skip == Some((x, y)) {
                continue;
            }
            let corners = [(x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1)];
            let vertices = corners.map(|p| {
                *points
                    .entry(p)
                    .or_insert_with(|| t.add_vertex(XYZ::new(p.0 as f32, p.1 as f32, 0.)))
            });
            let ring = t.add_loop(true);
            for i in 0..4 {
                let (a, b) = (vertices[i], vertices[(i + 1) % 4]);
                let pair = (a.0.min(b.0), a.0.max(b.0));
                let edge = *edges.entry(pair).or_insert_with(|| {
                    t.add_edge(
                        VertexId(pair.0),
                        VertexId(pair.1),
                        CurveGeometry::Line {
                            start: t.vertices[pair.0].point,
                            end: t.vertices[pair.1].point,
                        },
                        (0., 1.),
                    )
                });
                t.loops[ring.0].edges.push(if a.0 == pair.0 {
                    OrientedEdge::forward(edge)
                } else {
                    OrientedEdge::reversed(edge)
                });
            }
            let face = t.add_face(SurfaceGeometry::Plane(PlaneSurface::xy()), ring);
            t.shells[shell.0].faces.push(face);
            crate::exact_planar_pcurve::populate_planar_face_pcurves(
                &mut t,
                face,
                XYZ::new(0., 0., 0.),
                XYZ::new(1., 0., 0.),
                XYZ::new(0., 1., 0.),
                1e-5,
            )
            .unwrap();
        }
    }
    encode(&t)
}
pub(super) fn encode(t: &BRepTopology) -> DirectBodySource {
    let mut n = 0;
    DirectBodySource::from_brep(t, 1e-5, &mut || {
        n += 1;
        alloc::format!("grid-{n}")
    })
    .unwrap()
}
pub(super) fn incidences(s: &DirectBodySource) -> BTreeMap<String, Vec<usize>> {
    let t = s.to_brep().unwrap();
    let mut uses = BTreeMap::new();
    for (i, f) in t.topology.faces.iter().enumerate() {
        for l in core::iter::once(&f.outer_loop).chain(f.inner_loops.iter()) {
            for e in &t.topology.loops[l.0].edges {
                uses.entry(s.edges[e.edge_id.0].id.clone())
                    .or_insert_with(Vec::new)
                    .push(i);
            }
        }
    }
    uses
}
pub(super) fn total_area(s: &DirectBodySource) -> f64 {
    let d = s.to_brep().unwrap();
    (0..s.faces.len())
        .map(|i| {
            crate::exact_face_area::measure_face_area(&d.topology, FaceId(i), Default::default())
                .unwrap()
        })
        .sum()
}
pub(super) fn roundtrip(s: &DirectBodySource) {
    #[cfg(feature = "std")]
    {
        let bytes = serde_json::to_vec(s).unwrap();
        let read: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(&read, s);
        read.to_brep().unwrap();
    }
    s.to_brep().unwrap();
}
