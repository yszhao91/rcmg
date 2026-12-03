use super::*;
use rcmg_core::XYZ;

fn triangle() -> (Vec<XYZ<f64>>, Vec<[usize; 3]>) {
    (
        vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        ],
        vec![[0, 1, 2]],
    )
}

#[test]
fn open_surface_receives_boundary_walls() {
    let (vertices, faces) = triangle();
    let result = shell(&vertices, &faces, &ShellParams::default()).expect("开放面应可壳化");
    assert_eq!(result.side_faces.len(), 6);
    assert_eq!(result.combined_mesh().vertices.len(), 6);
    assert_eq!(result.combined_mesh().faces.len(), 8);
}

#[test]
fn invalid_inputs_return_structured_errors() {
    let (vertices, faces) = triangle();
    let invalid_thickness = ShellParams { thickness: 0.0, ..ShellParams::default() };
    assert_eq!(shell(&vertices, &faces, &invalid_thickness), Err(ShellError::InvalidThickness));
    let invalid_face = ShellParams { faces_to_remove: vec![3], ..ShellParams::default() };
    assert_eq!(shell(&vertices, &faces, &invalid_face), Err(ShellError::InvalidFaceIndex));
    assert_eq!(
        shell(&vertices, &[[0, 1, 4]], &ShellParams::default()),
        Err(ShellError::InvalidVertexIndex)
    );
}

#[test]
fn non_manifold_edges_are_rejected() {
    let vertices = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, -1.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0),
    ];
    let faces = [[0, 1, 2], [1, 0, 3], [0, 1, 4]];
    assert_eq!(
        shell(&vertices, &faces, &ShellParams::default()),
        Err(ShellError::TopologyError)
    );
}

#[test]
fn removed_face_creates_opening_boundary_only() {
    let vertices = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0),
    ];
    let faces = [[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]];
    let params = ShellParams { thickness: 0.1, faces_to_remove: vec![0], two_sided: false, corner_type: CornerType::Sharp };
    let result = shell(&vertices, &faces, &params).expect("四面体开口抽壳应成功");
    assert_eq!(result.outer_faces.len(), 3);
    assert_eq!(result.side_faces.len(), 6);
}

#[test]
fn two_sided_shell_offsets_both_layers() {
    let (vertices, faces) = triangle();
    let params = ShellParams { thickness: 0.2, two_sided: true, corner_type: CornerType::Rounded, ..ShellParams::default() };
    let result = shell(&vertices, &faces, &params).expect("双侧抽壳应成功");
    assert!(result.outer_vertices[0].z > vertices[0].z);
    assert!(result.inner_vertices[0].z < vertices[0].z);
}

#[test]
fn empty_mesh_remains_valid() {
    let result = shell::<f64>(&[], &[], &ShellParams::default()).expect("空网格应保持空结果");
    assert!(result.combined_mesh().vertices.is_empty());
    assert!(result.combined_mesh().faces.is_empty());
}
