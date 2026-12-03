//! 同一正文可挂原16ff与延迟诊断版；只锁原输出和失败证据，不复制三角化实现。
use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;
use rcmg_mesh::PolygonTriangulationError;

use super::{Vertex, triangulate};
use crate::tessellation::{TessellationError, TessellationUvPoint};

fn ring(points: &[[f32; 2]]) -> Vec<Vertex> {
    points
        .iter()
        .map(|uv| Vertex {
            uv: *uv,
            world: XYZ::new(uv[0], uv[1], -0.0),
            boundary_edge: None,
        })
        .collect()
}

fn uv_evidence(points: &[[f32; 2]]) -> Vec<TessellationUvPoint> {
    points
        .iter()
        .copied()
        .map(TessellationUvPoint::new)
        .collect()
}

fn expect_error(
    outer: &[[f32; 2]],
    holes: &[&[[f32; 2]]],
    reason: PolygonTriangulationError,
    cleaned_outer: &[[f32; 2]],
    cleaned_holes: &[&[[f32; 2]]],
) {
    let result = triangulate(ring(outer), holes.iter().map(|hole| ring(hole)).collect());
    assert_eq!(
        result,
        Err(TessellationError::InvalidPolygonTrim {
            reason,
            outer_vertex_count: cleaned_outer.len(),
            hole_vertex_counts: cleaned_holes.iter().map(|hole| hole.len()).collect(),
            outer_points: uv_evidence(cleaned_outer),
            hole_points: cleaned_holes.iter().map(|hole| uv_evidence(hole)).collect(),
        })
    );
}

fn expect_success(points: &[[f32; 2]], expected_indices: &[[usize; 3]]) {
    let actual = triangulate(ring(points), vec![]).expect("原简单环必须成功");
    let actual_bits = actual
        .iter()
        .map(|triangle| {
            triangle.map(|point| [point.x.to_bits(), point.y.to_bits(), point.z.to_bits()])
        })
        .collect::<Vec<_>>();
    let expected = expected_indices
        .iter()
        .map(|triangle| {
            triangle.map(|index| {
                [
                    points[index][0].to_bits(),
                    points[index][1].to_bits(),
                    (-0.0_f32).to_bits(),
                ]
            })
        })
        .collect::<Vec<_>>();
    assert_eq!(actual_bits, expected);
}

#[test]
fn topo_polygon_diagnostics_success_preserves_payload_order_and_bits() {
    expect_success(&[[-0.0, 0.0], [3.0, 0.0], [0.0, 2.0]], &[[0, 1, 2]]);
    expect_success(
        &[[-0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]],
        &[[3, 0, 1], [1, 2, 3]],
    );
}

#[test]
fn topo_polygon_diagnostics_success_keeps_hole_area_and_world_payload() {
    let outer = [[-4.0, -4.0], [4.0, -4.0], [4.0, 4.0], [-4.0, 4.0]];
    let hole = [[-1.0, -1.0], [-1.0, 1.0], [1.0, 1.0], [1.0, -1.0]];
    let triangles = triangulate(ring(&outer), vec![ring(&hole)]).expect("原孔环必须成功");
    assert_eq!(triangles.len(), 8);
    let mut area = 0.0_f64;
    for [a, b, c] in triangles {
        for point in [a, b, c] {
            assert!(
                outer
                    .iter()
                    .chain(hole.iter())
                    .any(|uv| point.x == uv[0] && point.y == uv[1])
            );
            assert_eq!(point.z.to_bits(), (-0.0_f32).to_bits());
        }
        let twice = f64::from(b.x - a.x) * f64::from(c.y - a.y)
            - f64::from(b.y - a.y) * f64::from(c.x - a.x);
        assert!(twice > 0.0);
        area += twice * 0.5;
    }
    assert_eq!(area, 60.0);
}

#[test]
fn topo_polygon_diagnostics_empty_outer_keeps_all_holes_and_signed_zero() {
    let first = [[-0.0, -0.0], [2.0, 0.0], [0.0, 2.0]];
    let second = [[10.0, 10.0], [11.0, 10.0], [10.0, 11.0]];
    expect_error(
        &[],
        &[&first, &second],
        PolygonTriangulationError::EmptyOuterLoop,
        &[],
        &[&first, &second],
    );
}

#[test]
fn topo_polygon_diagnostics_degenerate_hole_keeps_cleaned_outer_order() {
    let outer = [
        [-0.0, -0.0],
        [2.0, 0.0],
        [4.0, 0.0],
        [4.0, 4.0],
        [0.0, 4.0],
        [-0.0, -0.0],
    ];
    let cleaned = [[-0.0, -0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];
    let hole = [[1.0, 1.0], [1.0, 2.0]];
    expect_error(
        &outer,
        &[&hole],
        PolygonTriangulationError::DegenerateLoop,
        &cleaned,
        &[&hole],
    );
}

#[test]
fn topo_polygon_diagnostics_invisible_hole_keeps_original_typed_reason() {
    let outer = [[-4.0, -4.0], [4.0, -4.0], [4.0, 4.0], [-4.0, 4.0]];
    let hole = [[10.0, 10.0], [10.0, 11.0], [11.0, 11.0], [11.0, 10.0]];
    expect_error(
        &outer,
        &[&hole],
        PolygonTriangulationError::InvisibleHoleBridge,
        &outer,
        &[&hole],
    );
}
