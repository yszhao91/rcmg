//! 共线细分的退化负载；验证数据组织而非提高预算规避。
use rcmg_core::XY;
use rcmg_geometry::Polygon2;
use rcmg_topo::polygon::{PolygonOptions, normalize_polygons};

#[test]
fn cancellation_during_real_work_does_not_return_a_partial_set() {
    use rcmg_topo::{
        BooleanOp,
        polygon::{PolygonError, polygon_boolean_with},
    };
    let input = [Polygon2::new(
        (0..64)
            .map(|i| {
                let t = i as f64 / 64. * core::f64::consts::TAU;
                XY::new(t.cos(), t.sin())
            })
            .collect(),
    )];
    let before = input.clone();
    let mut last = 0;
    let result = polygon_boolean_with(&input, &[], BooleanOp::Union, Default::default(), |work| {
        last = work;
        work <= 500
    });
    assert_eq!(result, Err(PolygonError::Cancelled));
    assert!(last > 500);
    assert_eq!(input, before);
}
#[test]
fn collinear_subdivision_uses_local_candidates_not_whole_column_scans() {
    let subdivisions = 4096;
    let mut vertices = vec![XY::new(0., 0.), XY::new(1., 0.)];
    vertices.extend((1..=subdivisions).map(|i| XY::new(1., i as f64 / subdivisions as f64)));
    vertices.push(XY::new(0., 1.));
    let input = Polygon2::new(vertices);
    let options = PolygonOptions {
        max_work: 2_000_000,
        ..Default::default()
    };
    let output = normalize_polygons(&[input], options).unwrap();
    assert!((output.area_m2().unwrap() - 1.).abs() < 1e-10);
    assert_eq!(output.regions.len(), 1);
}
