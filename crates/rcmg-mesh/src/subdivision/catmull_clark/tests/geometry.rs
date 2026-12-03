use super::*;

#[test]
fn two_valence_interior_vertex_keeps_parallel_links_in_the_manifold_fan() {
    let mut input = square();
    input.vertices.push([0., 0., 1.]);
    input.faces.push(vec![0, 3, 4, 1]);
    let output = run(&input).unwrap().mesh;
    near(output.vertices[0], [0.4375, 0.4375, 0.0625]);
    assert!(topology::build(&output).is_ok());
}

#[test]
fn affine_transformation_commutes_with_refinement() {
    let input = square();
    let transform = |p: [f32; 3]| [2. * p[0] + p[1] + 3., 3. * p[1] - 5., p[2] + 1.];
    let transformed = IndexedPolygonMesh {
        vertices: input.vertices.iter().copied().map(transform).collect(),
        faces: input.faces.clone(),
    };
    let original = run(&input).unwrap().mesh;
    let output = run(&transformed).unwrap().mesh;
    assert_eq!(output.faces, original.faces);
    for (a, b) in original.vertices.into_iter().zip(output.vertices) {
        near(transform(a), b);
    }
}

#[test]
fn three_level_grid_retains_a_single_watertight_interior_adjacency() {
    let result = subdivide_catmull_clark(
        &square(),
        CatmullClarkOptions { iterations: 3 },
        Default::default(),
    )
    .unwrap();
    assert_eq!(
        (result.mesh.vertices.len(), result.mesh.faces.len()),
        (81, 64)
    );
    assert!(topology::build(&result.mesh).is_ok());
}
