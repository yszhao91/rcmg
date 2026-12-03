//! 原公开UV别名只准唯一真实Vertex；不以近点或world位置焊接不同身份。
#![cfg(feature = "std")]
use rcmg_cad::api::modeling::direct::*;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry};

fn source(pairs: &[[[f32; 2]; 2]]) -> DirectBodySource {
    let mut topology = BRepTopology::new();
    for pair in pairs {
        let points = pair.map(|p| XYZ::new(p[0], p[1], 0.));
        let vertices = points.map(|p| topology.add_vertex(p));
        topology.add_edge(
            vertices[0],
            vertices[1],
            CurveGeometry::Line {
                start: points[0],
                end: points[1],
            },
            (0., 1.),
        );
    }
    let roots = rcmg_topo::exact_validation::infer_exact_brep_roots(&topology).unwrap();
    let mut serial = 0;
    DirectBodySource::from_brep_with_roots(&topology, 1e-5, roots.roots(), &mut || {
        serial += 1;
        format!("public_alias_{serial}")
    })
    .unwrap()
}
fn reject(source: &DirectBodySource, start: [f32; 2]) {
    let snapshot = source.clone();
    let error = insert_planar_root_line(
        source,
        DirectBodyRootLineRequest {
            plane: DirectBodyPlane {
                origin: [0.; 3],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            start,
            end: [-1., -1.],
            endpoint_vertices: [None, None],
        },
        Default::default(),
        &mut || panic!("歧义或近点不能申请持久身份"),
    )
    .unwrap_err();
    assert!(
        matches!(error, DirectBodyLineError::UncertifiedJunction),
        "{error:?}"
    );
    assert_eq!(source, &snapshot);
}
#[test]
fn two_real_vertex_ids_with_one_exact_public_uv_are_ambiguous_and_never_merged() {
    let source = source(&[[[0., 0.], [1., 0.]], [[0., 0.], [0., 1.]]]);
    source.to_brep().unwrap();
    assert_eq!(source.vertices.len(), 4);
    assert_ne!(source.vertices[0].id, source.vertices[2].id);
    reject(&source, [0., 0.]);
}
#[test]
fn one_ulp_near_a_real_endpoint_is_not_a_public_uv_alias() {
    let source = source(&[[[0., 0.], [1., 0.]]]);
    reject(&source, [f32::from_bits(1f32.to_bits() + 1), 0.]);
}
