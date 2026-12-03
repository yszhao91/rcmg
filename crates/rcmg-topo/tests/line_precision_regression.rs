//! 严格仿射Line不能把世界f32求值舍入残差误作曲率；沿原公开入口复现。

use rcmg_core::XYZ;
use rcmg_topo::tessellation::{
    TessellationOptions, evaluate_curve, tessellate_curve, tessellate_edge,
};
use rcmg_topo::{BRepTopology, CurveGeometry};

const BASE: u32 = 0x461c_4000;
const RANGE: (f32, f32) = (f32::from_bits(0x3dcc_cccc), 0.25);

fn support() -> CurveGeometry {
    CurveGeometry::Line {
        start: XYZ::new(f32::from_bits(BASE), 0.0, 0.0),
        end: XYZ::new(f32::from_bits(BASE + 5), 0.0, 0.0),
    }
}

fn bits(point: XYZ<f32>) -> [u32; 3] {
    [point.x.to_bits(), point.y.to_bits(), point.z.to_bits()]
}

#[test]
fn trimmed_affine_line_keeps_public_curve_success_at_original_tolerance() {
    let curve = support();
    let a = evaluate_curve(&curve, RANGE.0);
    let b = evaluate_curve(&curve, RANGE.1);
    let middle = evaluate_curve(&curve, (RANGE.0 + RANGE.1) * 0.5);
    assert_eq!((middle - (a + b) * 0.5).length().to_bits(), 0x3a80_0000);
    let mut failures = Vec::new();
    for depth in [8, 12, 16] {
        for range in [RANGE, (RANGE.1, RANGE.0)] {
            let result = tessellate_curve(
                &curve,
                range,
                TessellationOptions {
                    chord_tolerance: 1.0e-4,
                    max_curve_depth: depth,
                },
            );
            let points = match result {
                Ok(points) => points,
                Err(error) => {
                    failures.push((depth, range, error));
                    continue;
                }
            };
            assert_eq!(bits(points[0]), bits(evaluate_curve(&curve, range.0)));
            assert_eq!(
                bits(*points.last().unwrap()),
                bits(evaluate_curve(&curve, range.1))
            );
        }
    }
    assert!(
        failures.is_empty(),
        "严格Line不应因世界求值噪声误拒绝: {failures:?}"
    );
}

#[test]
fn trimmed_affine_line_keeps_public_brep_edge_success_at_original_tolerance() {
    let curve = support();
    let mut failures = Vec::new();
    for range in [RANGE, (RANGE.1, RANGE.0)] {
        let a = evaluate_curve(&curve, range.0);
        let b = evaluate_curve(&curve, range.1);
        let mut brep = BRepTopology::new();
        let first = brep.add_vertex(a);
        let last = brep.add_vertex(b);
        let edge = brep.add_edge(first, last, curve.clone(), range);
        for depth in [8, 12, 16] {
            let result = tessellate_edge(
                &brep,
                edge,
                TessellationOptions {
                    chord_tolerance: 1.0e-4,
                    max_curve_depth: depth,
                },
            );
            let points = match result {
                Ok(points) => points,
                Err(error) => {
                    failures.push((depth, range, error));
                    continue;
                }
            };
            assert_eq!(bits(points[0]), bits(a));
            assert_eq!(bits(*points.last().unwrap()), bits(b));
        }
    }
    assert!(
        failures.is_empty(),
        "原公共BRep边不应误拒绝其Line: {failures:?}"
    );
}

#[test]
fn same_untrimmed_line_keeps_original_two_endpoints_in_both_directions() {
    let curve = support();
    for range in [(0.0, 1.0), (1.0, 0.0)] {
        let points = tessellate_curve(&curve, range, TessellationOptions::default()).unwrap();
        assert_eq!(
            points.into_iter().map(bits).collect::<Vec<_>>(),
            vec![
                bits(evaluate_curve(&curve, range.0)),
                bits(evaluate_curve(&curve, range.1))
            ]
        );
    }
}

/// After专用：Line类型证书返回原evaluate两端点；旧裁剪输出可能含重复量化点。
#[test]
fn affine_line_certificate_returns_exact_two_evaluated_endpoints() {
    let curve = support();
    for range in [RANGE, (RANGE.1, RANGE.0), (-1.0, 2.0), (RANGE.0, RANGE.0)] {
        let a = evaluate_curve(&curve, range.0);
        let b = evaluate_curve(&curve, range.1);
        let expected = vec![bits(a), bits(b)];
        let mut brep = BRepTopology::new();
        let first = brep.add_vertex(a);
        let last = brep.add_vertex(b);
        let edge = brep.add_edge(first, last, curve.clone(), range);
        for depth in [0, 8, 12, 16] {
            let options = TessellationOptions {
                chord_tolerance: 1.0e-4,
                max_curve_depth: depth,
            };
            let points = tessellate_curve(&curve, range, options).unwrap();
            assert_eq!(
                points.into_iter().map(bits).collect::<Vec<_>>(),
                expected,
                "原公开曲线的Line证书必须保两端点位序: range={range:?}, depth={depth}"
            );
            let points = tessellate_edge(&brep, edge, options).unwrap();
            assert_eq!(
                points.into_iter().map(bits).collect::<Vec<_>>(),
                expected,
                "原公开BRep边必须复用同一Line证书: range={range:?}, depth={depth}"
            );
        }
    }
}
