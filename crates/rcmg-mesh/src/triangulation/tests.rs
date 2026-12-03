//! 原孔洞三角化测试逐字职责迁移。
use alloc::{vec, vec::Vec};

use super::{PlanarPolygonVertex, PolygonTriangulationOptions, triangulate_planar_polygon};

#[test]
fn triangulates_multiple_holes_with_area_conservation() {
    let rectangle = ring(&[[-6.0, -4.0], [6.0, -4.0], [6.0, 4.0], [-6.0, 4.0]]);
    let mounting_holes = [[-4.5, -2.5], [4.5, -2.5], [4.5, 2.5], [-4.5, 2.5]]
        .into_iter()
        .map(|center| circle(center, 0.55, 32))
        .collect::<Vec<_>>();
    assert_area(
        &rectangle,
        &mounting_holes,
        96.0 - 4.0 * core::f64::consts::PI * 0.55_f64.powi(2),
        0.08,
    );

    let flange = circle([0.0, 0.0], 6.0, 96);
    let mut flange_holes = vec![circle([0.0, 0.0], 2.0, 48)];
    flange_holes.extend((0..6).map(|index| {
        let angle = index as f64 * core::f64::consts::TAU / 6.0;
        circle([4.25 * angle.cos(), 4.25 * angle.sin()], 0.45, 24)
    }));
    let expected = core::f64::consts::PI * (36.0 - 4.0 - 6.0 * 0.45_f64.powi(2));
    assert_area(&flange, &flange_holes, expected, 0.35);
}

#[test]
fn triangulates_framed_plate_with_dense_border_hole_system() {
    let outer = ring(&[[-65.0, -55.0], [65.0, -55.0], [65.0, 55.0], [-65.0, 55.0]]);
    let mut holes = vec![ring(&[
        [-59.0, -49.0],
        [-59.0, 49.0],
        [59.0, 49.0],
        [59.0, -49.0],
    ])];
    let centers = [
        [-62.0, -52.0],
        [0.0, -52.0],
        [62.0, -52.0],
        [-62.0, 52.0],
        [0.0, 52.0],
        [62.0, 52.0],
    ];
    holes.extend(centers.into_iter().map(|center| circle(center, 2.1, 16)));
    let circle_area = 0.5 * 16.0 * 2.1_f64.powi(2) * (core::f64::consts::TAU / 16.0).sin();
    let expected = 130.0 * 110.0 - 118.0 * 98.0 - centers.len() as f64 * circle_area;
    assert_area(&outer, &holes, expected, 1.0e-8);
}

fn assert_area(
    outer: &[PlanarPolygonVertex<[f64; 2]>],
    holes: &[Vec<PlanarPolygonVertex<[f64; 2]>>],
    expected: f64,
    tolerance: f64,
) {
    let triangles = triangulate_planar_polygon(
        outer,
        holes,
        PolygonTriangulationOptions {
            distance_tolerance: 1.0e-10,
        },
    )
    .expect("多孔多边形必须可以稳定三角化");
    let area = triangles
        .iter()
        .map(|triangle| {
            let [a, b, c] = *triangle;
            let doubled = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            assert!(doubled > 0.0, "三角化结果必须统一为正方向");
            doubled * 0.5
        })
        .sum::<f64>();
    assert!(
        (area - expected).abs() <= tolerance,
        "area={area} expected={expected}"
    );
}

fn ring(points: &[[f64; 2]]) -> Vec<PlanarPolygonVertex<[f64; 2]>> {
    points
        .iter()
        .copied()
        .map(|point| PlanarPolygonVertex {
            point,
            payload: point,
        })
        .collect()
}

fn circle(center: [f64; 2], radius: f64, segments: usize) -> Vec<PlanarPolygonVertex<[f64; 2]>> {
    ring(
        &(0..segments)
            .map(|index| {
                let angle = index as f64 * core::f64::consts::TAU / segments as f64;
                [
                    center[0] + radius * angle.cos(),
                    center[1] + radius * angle.sin(),
                ]
            })
            .collect::<Vec<_>>(),
    )
}
