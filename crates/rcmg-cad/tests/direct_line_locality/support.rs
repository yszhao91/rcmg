//! 公开来源夹具：只声明有限Line和native关联，不实现求交、组面或空间查询。
pub use rcmg_cad::api::modeling::direct::*;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, EdgeId, ExactTopologyEntity as E};
use std::collections::BTreeMap;

pub fn xy() -> DirectBodyPlane {
    DirectBodyPlane {
        origin: [0.; 3],
        u_axis: [1., 0., 0.],
        v_axis: [0., 1., 0.],
    }
}
pub fn ids() -> impl FnMut() -> String {
    let mut n = 0;
    move || {
        n += 1;
        format!("locality_{n}")
    }
}
pub fn source(
    local: &[[[f32; 2]; 2]],
    remote: usize,
    allocate: &mut impl FnMut() -> String,
) -> DirectBodySource {
    let mut t = BRepTopology::new();
    let mut vertices = BTreeMap::new();
    let mut line = |points: [[f32; 3]; 2]| {
        let mut at = Vec::new();
        for p in points {
            let id = *vertices
                .entry(p.map(f32::to_bits))
                .or_insert_with(|| t.add_vertex(XYZ::new(p[0], p[1], p[2])));
            at.push(id);
        }
        let [a, b] = points.map(|p| XYZ::new(p[0], p[1], p[2]));
        t.add_edge(
            at[0],
            at[1],
            CurveGeometry::Line { start: a, end: b },
            (0., 1.),
        );
    };
    for p in local {
        line(p.map(|p| [p[0], p[1], 0.]));
    }
    for i in 0..remote {
        let x = 100. + 4. * i as f32;
        line([[x, -1., 0.], [x, 1., 0.]]);
    }
    // 真正不相关Plane也有非空native行，防止“保留”断言因空表而虚绿。
    line([[0., -1., 5.], [0., 1., 5.]]);
    let roots = (0..t.edges.len())
        .map(|i| E::Edge(EdgeId(i)))
        .collect::<Vec<_>>();
    let s = DirectBodySource::from_brep_with_roots(&t, 1e-5, &roots, allocate).unwrap();
    native(s, &t, allocate)
}
fn native(
    mut s: DirectBodySource,
    t: &BRepTopology,
    allocate: &mut impl FnMut() -> String,
) -> DirectBodySource {
    s.version = NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION;
    s.analytic_curves = Some(Vec::new());
    let supports = [0., 5.].map(|z| DirectBodyPlaneSupport {
        id: allocate(),
        plane: DirectBodyPlane {
            origin: [0., 0., z],
            ..xy()
        },
    });
    s.planar_vertex_parameters = Some(
        s.vertices
            .iter()
            .map(|v| {
                let plane = &supports[usize::from(v.position[2] == 5.)];
                DirectBodyPlanarVertexParameter {
                    vertex_id: v.id.clone(),
                    plane_id: plane.id.clone(),
                    uv: [v.position[0], v.position[1]],
                }
            })
            .collect(),
    );
    s.planar_edge_parameters = Some(
        t.edges
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let a = t.vertices[e.start_vertex.0].point;
                let b = t.vertices[e.end_vertex.0].point;
                DirectBodyPlanarEdgeParameter {
                    edge_id: s.edges[i].id.clone(),
                    plane_id: supports[usize::from(a.z == 5.)].id.clone(),
                    geometry: DirectBodyPCurveGeometry::Line {
                        origin: [a.x, a.y],
                        direction: [b.x - a.x, b.y - a.y],
                    },
                    parameter_range: [0., 1.],
                }
            })
            .collect(),
    );
    // 空XY子源仍保真实z5线；只声明被实际Edge关联拥有的支撑，不能造孤立Plane。
    s.plane_supports = Some(
        supports
            .into_iter()
            .filter(|support| {
                s.planar_edge_parameters
                    .as_ref()
                    .unwrap()
                    .iter()
                    .any(|edge| edge.plane_id == support.id)
            })
            .collect(),
    );
    s.to_brep().unwrap();
    s
}
pub fn request(s: &DirectBodySource, p: [[f32; 2]; 2]) -> DirectBodyRootLineRequest<'_> {
    DirectBodyRootLineRequest {
        plane: xy(),
        start: p[0],
        end: p[1],
        endpoint_vertices: p.map(|uv| {
            s.vertices
                .iter()
                .find(|v| v.position == [uv[0], uv[1], 0.])
                .map(|v| v.id.as_str())
        }),
    }
}
pub fn retain_rows(old: &DirectBodySource, new: &DirectBodySource) {
    retain_except(old, new, &[])
}
pub fn retain_except(old: &DirectBodySource, new: &DirectBodySource, cut: &[String]) {
    for v in &old.vertices {
        let n = new.vertices.iter().find(|n| n.id == v.id).unwrap();
        assert_eq!(
            serde_json::to_vec(v).unwrap(),
            serde_json::to_vec(n).unwrap()
        );
    }
    for e in &old.edges {
        if cut.contains(&e.id) {
            continue;
        }
        let n = new.edges.iter().find(|n| n.id == e.id).unwrap();
        assert_eq!(
            serde_json::to_vec(e).unwrap(),
            serde_json::to_vec(n).unwrap()
        );
    }
    for row in old.plane_supports.as_ref().unwrap() {
        let n = new
            .plane_supports
            .as_ref()
            .unwrap()
            .iter()
            .find(|n| n.id == row.id)
            .unwrap();
        assert_eq!(
            serde_json::to_vec(row).unwrap(),
            serde_json::to_vec(n).unwrap()
        );
    }
    for row in old.planar_vertex_parameters.as_ref().unwrap() {
        let n = new
            .planar_vertex_parameters
            .as_ref()
            .unwrap()
            .iter()
            .find(|n| n.plane_id == row.plane_id && n.vertex_id == row.vertex_id)
            .unwrap();
        assert_eq!(
            serde_json::to_vec(row).unwrap(),
            serde_json::to_vec(n).unwrap()
        );
    }
    for row in old.planar_edge_parameters.as_ref().unwrap() {
        if cut.contains(&row.edge_id) {
            continue;
        }
        let n = new
            .planar_edge_parameters
            .as_ref()
            .unwrap()
            .iter()
            .find(|n| n.plane_id == row.plane_id && n.edge_id == row.edge_id)
            .unwrap();
        assert_eq!(
            serde_json::to_vec(row).unwrap(),
            serde_json::to_vec(n).unwrap()
        );
    }
}

/// 由公开带孔Face声明旧void；不是把新画内圈自动判孔。
pub fn existing_hole(remote: usize, allocate: &mut impl FnMut() -> String) -> DirectBodySource {
    let holes = vec![vec![[0.75, 0.75], [0.75, 1.25], [1.25, 1.25], [1.25, 0.75]]];
    let face = create_planar_face(
        PlanarFaceRequest {
            plane: xy(),
            outer: &[[0., 0.], [2., 0.], [2., 2.], [0., 2.]],
            holes: &holes,
            tolerance: 1e-5,
        },
        allocate,
    )
    .unwrap();
    merge_face(face, &[], remote, allocate)
}
pub fn existing_island(remote: usize, allocate: &mut impl FnMut() -> String) -> DirectBodySource {
    let face = create_planar_face(
        PlanarFaceRequest {
            plane: xy(),
            outer: &[[0.75, 0.75], [1.25, 0.75], [1.25, 1.25], [0.75, 1.25]],
            holes: &[],
            tolerance: 1e-5,
        },
        allocate,
    )
    .unwrap();
    merge_face(
        face,
        &[
            [[0., 0.], [2., 0.]],
            [[2., 0.], [2., 2.]],
            [[2., 2.], [0., 2.]],
        ],
        remote,
        allocate,
    )
}
fn merge_face(
    face: DirectBodySource,
    local: &[[[f32; 2]; 2]],
    remote: usize,
    allocate: &mut impl FnMut() -> String,
) -> DirectBodySource {
    let mut decoded = face.to_brep().unwrap();
    let far = source(local, remote, allocate).to_brep().unwrap();
    let maps = rcmg_cad::api::kernel::topology::append_brep(&mut decoded.topology, &far.topology);
    decoded.roots.extend(maps.edges.into_iter().map(E::Edge));
    let s =
        DirectBodySource::from_brep_with_roots(&decoded.topology, 1e-5, &decoded.roots, allocate)
            .unwrap();
    native(s, &decoded.topology, allocate)
}
pub fn total_area(s: &DirectBodySource) -> f64 {
    use rcmg_cad::api::analysis::measurement::{ExactFaceAreaOptions, measure_face_area};
    let d = s.to_brep().unwrap();
    (0..s.faces.len())
        .map(|i| {
            measure_face_area(
                &d.topology,
                rcmg_topo::FaceId(i),
                ExactFaceAreaOptions::default(),
            )
            .unwrap()
        })
        .sum()
}
pub fn draw(
    s: &DirectBodySource,
    p: [[f32; 2]; 2],
    a: &mut impl FnMut() -> String,
) -> DirectBodySource {
    let frozen = serde_json::to_vec(s).unwrap();
    let DirectBodyLineEditResult::Changed(edit) =
        insert_planar_root_line(s, request(s, p), Default::default(), a).unwrap()
    else {
        panic!("本笔必须真实Changed")
    };
    assert_eq!(serde_json::to_vec(s).unwrap(), frozen);
    edit.source
}
