//! 原二维多孔三角化必须传播数值拒绝，不能假装没有可见桥。
use rcmg_mesh::{
    PlanarPolygonVertex, PolygonTriangulationError, PolygonTriangulationOptions,
    triangulate_planar_polygon,
};
fn ring(points: &[[f64; 2]]) -> Vec<PlanarPolygonVertex<usize>> {
    points
        .iter()
        .enumerate()
        .map(|(payload, point)| PlanarPolygonVertex {
            point: *point,
            payload,
        })
        .collect()
}
#[test]
fn winding_mesh_extreme_final_triangle_reports_numerical_failure() {
    let outer = ring(&[
        [0.0, 0.0],
        [f64::from_bits(0x7fe0000000000000), 0.0],
        [0.0, 1.0],
    ]);
    let options = PolygonTriangulationOptions {
        distance_tolerance: 1.0e-10,
    };
    assert_eq!(
        triangulate_planar_polygon(&outer, &[], options),
        Err(PolygonTriangulationError::NumericalFailure)
    );
}
#[test]
fn winding_mesh_bridge_does_not_turn_unsupported_range_into_invisible_hole() {
    let large = 2.0_f64.powi(600);
    let outer = ring(&[[0.0, 0.0], [large, 0.0], [large, 2.0], [0.0, 2.0]]);
    let hole = ring(&[[1.0, 0.5], [2.0, 0.5], [2.0, 1.0], [1.0, 1.0]]);
    let options = PolygonTriangulationOptions {
        distance_tolerance: 1.0e-10,
    };
    assert_eq!(
        triangulate_planar_polygon(&outer, &[hole], options),
        Err(PolygonTriangulationError::NumericalFailure)
    );
}
