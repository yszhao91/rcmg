//! 宽相只证明分离：穿越面角点全在外、孔/凹域保守回退及未知工具负控。
use super::*;
use crate::direct_body_source::{
    DirectBodyPlane, DirectBodySource, PlanarFaceRequest, create_planar_face, extrude_open_face,
};

fn allocate(prefix: &str) -> impl FnMut() -> alloc::string::String + '_ {
    let mut n = 0;
    move || {
        n += 1;
        alloc::format!("{prefix}_{n}")
    }
}

fn face(z: f32, outer: &[[f32; 2]], holes: &[alloc::vec::Vec<[f32; 2]>]) -> DirectBodySource {
    create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [0., 0., z],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            outer,
            holes,
            tolerance: 1e-5,
        },
        &mut allocate("face"),
    )
    .unwrap()
}

fn swept(outer: &[[f32; 2]], holes: &[alloc::vec::Vec<[f32; 2]>]) -> BRepTopology {
    let source = face(0., outer, holes);
    extrude_open_face(&source, &source.faces[0].id, 1., &mut allocate("tool"))
        .unwrap()
        .source
        .to_brep()
        .unwrap()
        .topology
}

const SQUARE: [[f32; 2]; 4] = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]];

#[test]
fn finite_whole_face_separation_does_not_inspect_only_vertices_inside_footprint() {
    let tool = swept(&SQUARE, &[]);
    let far = face(
        0.5,
        &[[3., -0.25], [4., -0.25], [4., 0.25], [3., 0.25]],
        &[],
    )
    .to_brep()
    .unwrap()
    .topology;
    certify(&far, FaceId(usize::MAX), &tool, 1e-5, |p| f64::from(p.z)).unwrap();
    let crossing = face(
        0.5,
        &[[-2., -0.25], [2., -0.25], [2., 0.25], [-2., 0.25]],
        &[],
    )
    .to_brep()
    .unwrap()
    .topology;
    let bounds = whole_bounds(&tool, 1e-5).unwrap();
    assert!(
        crossing
            .vertices
            .iter()
            .all(|v| !bounds.contains_point(v.point))
    );
    assert!(
        certify(&crossing, FaceId(usize::MAX), &tool, 1e-5, |p| f64::from(
            p.z
        ))
        .is_err()
    );
}

#[test]
fn hole_and_concave_voids_are_not_mistaken_for_a_certified_no_collision() {
    let inside_box = face(
        0.5,
        &[
            [-0.125, -0.125],
            [0.125, -0.125],
            [0.125, 0.125],
            [-0.125, 0.125],
        ],
        &[],
    )
    .to_brep()
    .unwrap()
    .topology;
    let hole = alloc::vec![[-0.5, -0.5], [-0.5, 0.5], [0.5, 0.5], [0.5, -0.5]];
    let ring = swept(&SQUARE, &[hole]);
    assert!(
        certify(&inside_box, FaceId(usize::MAX), &ring, 1e-5, |p| f64::from(
            p.z
        ))
        .is_err()
    );
    let concave = swept(
        &[
            [-1., -1.],
            [1., -1.],
            [1., -0.5],
            [-0.5, -0.5],
            [-0.5, 1.],
            [-1., 1.],
        ],
        &[],
    );
    assert!(
        certify(&inside_box, FaceId(usize::MAX), &concave, 1e-5, |p| {
            f64::from(p.z)
        })
        .is_err()
    );
}

#[test]
fn missing_tool_bounds_never_authorizes_front_side_geometry() {
    let source = face(0.5, &SQUARE, &[]).to_brep().unwrap().topology;
    assert!(
        certify(
            &source,
            FaceId(usize::MAX),
            &BRepTopology::new(),
            1e-5,
            |p| f64::from(p.z)
        )
        .is_err()
    );
}
