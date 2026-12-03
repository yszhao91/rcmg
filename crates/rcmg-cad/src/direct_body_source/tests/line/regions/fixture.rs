//! 真实公共Source构造与Line入口，固定XY/dyadic oracle不实现几何算法。
use super::*;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, ExactTopologyEntity as E};
pub(super) fn xy() -> DirectBodyPlane {
    DirectBodyPlane {
        origin: [0.; 3],
        u_axis: [1., 0., 0.],
        v_axis: [0., 1., 0.],
    }
}
pub(super) fn empty(a: &mut impl FnMut() -> String) -> DirectBodySource {
    DirectBodySource::from_brep_with_roots(&BRepTopology::new(), 1e-5, &[], a).unwrap()
}
pub(super) fn stroke(
    s: &DirectBodySource,
    start: [f32; 2],
    end: [f32; 2],
    a: &mut impl FnMut() -> String,
) -> DirectBodyLineChange {
    let vertex = |uv: [f32; 2]| {
        s.vertices
            .iter()
            .find(|v| v.position == [uv[0], uv[1], 0.])
            .map(|v| v.id.as_str())
    };
    changed(
        insert_planar_root_line(
            s,
            DirectBodyRootLineRequest {
                plane: xy(),
                start,
                end,
                endpoint_vertices: [vertex(start), vertex(end)],
            },
            DirectBodyLineBudget::default(),
            a,
        )
        .unwrap(),
    )
}
pub(super) fn ring(
    s: DirectBodySource,
    p: [[f32; 2]; 4],
    a: &mut impl FnMut() -> String,
) -> DirectBodySource {
    let mut source = s;
    for at in 0..4 {
        source = stroke(&source, p[at], p[(at + 1) % 4], a).source;
    }
    source
}
pub(super) fn total_area(s: &DirectBodySource) -> f64 {
    s.faces.iter().map(|f| area(s, &f.id)).sum()
}
pub(super) fn wire_square(a: &mut impl FnMut() -> String) -> DirectBodySource {
    let mut t = BRepTopology::new();
    let v = [[-2., -2.], [2., -2.], [2., 2.], [-2., 2.]]
        .map(|p| t.add_vertex(XYZ::new(p[0], p[1], 0.)));
    for at in 0..4 {
        let next = (at + 1) % 4;
        t.add_edge(
            v[at],
            v[next],
            CurveGeometry::Line {
                start: t.vertices[v[at].0].point,
                end: t.vertices[v[next].0].point,
            },
            (0., 1.),
        );
    }
    DirectBodySource::from_brep_with_roots(
        &t,
        1e-5,
        &(0..4)
            .map(|e| E::Edge(rcmg_topo::EdgeId(e)))
            .collect::<Vec<_>>(),
        a,
    )
    .unwrap()
}
pub(super) fn mixed(a: &mut impl FnMut() -> String) -> DirectBodySource {
    let plane = xy();
    let first = create_planar_face(
        PlanarFaceRequest {
            plane,
            outer: &[[-2., -2.], [2., -2.], [2., 2.], [-2., 2.]],
            holes: &[],
            tolerance: 1e-5,
        },
        a,
    )
    .unwrap();
    let mut t = first.to_brep().unwrap().topology;
    let second = create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [0., 0., 5.],
                ..plane
            },
            outer: &[[8., 8.], [10., 8.], [10., 10.], [8., 10.]],
            holes: &[],
            tolerance: 1e-5,
        },
        a,
    )
    .unwrap();
    crate::api::kernel::topology::append_brep(&mut t, &second.to_brep().unwrap().topology);
    t.add_vertex(XYZ::new(20., 21., 22.));
    let roots = rcmg_topo::exact_validation::infer_exact_brep_roots(&t).unwrap();
    DirectBodySource::from_brep_with_roots(&t, 1e-5, roots.roots(), a).unwrap()
}
