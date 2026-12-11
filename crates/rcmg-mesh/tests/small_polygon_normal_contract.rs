//! 距离容差(m)不能直接用于拒绝面积法向(m²)；原单位多边形索引保持。
use rcmg_core::XYZ;
#[test]
fn submillimetre_triangle_is_valid_at_micrometre_distance_tolerance() {
    let source = [
        XYZ::new(0_f64, 0., 0.),
        XYZ::new(0.0005, 0., 0.),
        XYZ::new(0., 0.0005, 0.),
    ];
    let triangles = rcmg_mesh::triangulation::triangulate_simple_polygon_3d(&source, 1e-6).unwrap();
    assert_eq!(triangles.len(), 1);
    let mut ids = triangles[0];
    ids.sort();
    assert_eq!(ids, [0, 1, 2]);
}
