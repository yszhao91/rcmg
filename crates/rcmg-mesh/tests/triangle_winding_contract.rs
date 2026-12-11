use rcmg_mesh::orientation::orient_triangle_winding_with_work;
#[test]
fn sparse_original_ids_and_orientation_are_preserved_without_dense_vertex_allocation() {
    let n = usize::MAX;
    let triangles = [[n - 3, n - 2, n - 1], [n - 1, n - 2, n]];
    let r = orient_triangle_winding_with_work(&triangles, &mut |_| Ok::<_, ()>(())).unwrap();
    assert!(r.consistent);
    assert!(!r.closed_incidence);
    assert_eq!(r.components, vec![0, 0]);
    assert_eq!(r.triangles, triangles);
}
#[test]
fn nonmanifold_star_reports_failure_without_quadratic_work_accounting() {
    let n = 2048;
    let input: Vec<_> = (0..n).map(|i| [0, 1, i + 2]).collect();
    let mut work = 0;
    let r = orient_triangle_winding_with_work(&input, &mut |amount| {
        work += amount;
        Ok::<_, ()>(())
    })
    .unwrap();
    assert!(!r.consistent);
    assert!(!r.closed_incidence);
    assert_eq!(r.triangles.len(), n);
    assert!(r.components.iter().all(|c| *c == 0));
    assert!(
        work < 30 * n,
        "high-level work={work}; not a wall-clock benchmark"
    );
}
#[test]
fn cancellation_is_not_returned_as_a_partial_winding() {
    let input = [[0, 1, 2]];
    let r = orient_triangle_winding_with_work(&input, &mut |_| Err("cancelled"));
    assert_eq!(r, Err("cancelled"));
}
