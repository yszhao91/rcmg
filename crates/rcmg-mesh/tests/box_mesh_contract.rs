use rcmg_core::{Mat3, Vec3};
use rcmg_geometry::{OBB, Point3};
use rcmg_mesh::{
    IndexedTriangleMesh,
    primitives::{BoxMeshError, append_obb_mesh},
};

#[test]
fn box_append_preserves_indices_winding_and_rejects_atomically() {
    let mut mesh = IndexedTriangleMesh {
        vertices: vec![[9., 9., 9.]],
        triangles: vec![],
    };
    let mut box3 = OBB::new(
        Point3::new(1., 2., 3.),
        Mat3::identity(),
        Vec3::new(1., 2., 3.),
    );
    append_obb_mesh(&mut mesh, &box3, 9).unwrap();
    assert_eq!(mesh.vertices[1], [0., 0., 0.]);
    assert_eq!(mesh.vertices[7], [2., 4., 6.]);
    assert_eq!(mesh.triangles[0], [1, 4, 3]);
    assert_eq!(mesh.triangles.len(), 12);
    let before = mesh.clone();
    assert!(matches!(
        append_obb_mesh(&mut mesh, &box3, 16),
        Err(BoxMeshError::VertexBudget { .. })
    ));
    assert_eq!(mesh, before);
    box3.center = Point3::new(f64::MAX, 0., 0.);
    assert_eq!(
        append_obb_mesh(&mut mesh, &box3, 17),
        Err(BoxMeshError::InvalidBox)
    );
    assert_eq!(mesh, before);
}
