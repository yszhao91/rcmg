use super::*;

#[test]
fn original_halfedge_adapter_preserves_face_point_order_and_repairs_shared_twins() {
    use crate::{HalfedgeMesh, catmull_clark_subdivide_checked};
    use rcmg_core::XYZ;
    let mut input = HalfedgeMesh::new();
    for p in [
        [0., 0., 0.],
        [1., 0., 0.],
        [1., 1., 0.],
        [0., 1., 0.],
        [2., 0., 0.],
    ] {
        input.add_vertex(XYZ::new(p[0], p[1], p[2]));
    }
    input.add_face(&[0, 1, 2, 3]);
    input.add_face(&[1, 4, 2]);
    let output = catmull_clark_subdivide_checked(&input, Default::default()).unwrap();
    near(
        [
            output.vertices[0].position.x,
            output.vertices[0].position.y,
            output.vertices[0].position.z,
        ],
        [0.5, 0.5, 0.],
    );
    assert_eq!((output.vertices.len(), output.faces.len()), (13, 7));
    for (i, e) in output.halfedges.iter().enumerate() {
        if let Some(twin) = e.twin {
            assert_eq!(output.halfedges[twin].twin, Some(i));
        }
    }
    input.halfedges[0].next = Some(usize::MAX);
    assert_eq!(
        catmull_clark_subdivide_checked(&input, Default::default()).unwrap_err(),
        CatmullClarkError::InvalidHalfedgeTopology
    );
}
