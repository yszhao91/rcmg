//! 以有界整数网格独立检查耳边界、孔覆盖、正面积交叠和非共形 T 节点。
#[path = "support/polygon_work.rs"]
mod support;

use rcmg_mesh::{PlanarPolygonVertex, triangulate_planar_polygon};
use support::{area, cases, options};

type Point = [i64; 2];

fn cross(a: Point, b: Point, c: Point) -> i64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn integer(point: [f64; 2]) -> Point {
    point.map(|value| {
        assert!(value.is_finite() && value.abs() <= 8.0);
        let exact = value as i64;
        assert_eq!(exact as f64, value);
        exact
    })
}

// 凸多边形分离轴定理：所有边法向的投影都严格交叠，才有正面积交集。
// 此处只用于小整数测试预言，不参与生产三角化，乘加均远低于 i64 上限。
fn positive_overlap(left: &[Point], right: &[Point]) -> bool {
    for polygon in [left, right] {
        for index in 0..polygon.len() {
            let a = polygon[index];
            let b = polygon[(index + 1) % polygon.len()];
            let normal = [a[1] - b[1], b[0] - a[0]];
            assert_ne!(normal, [0, 0]);
            let interval = |points: &[Point]| {
                points.iter().fold((i64::MAX, i64::MIN), |(lo, hi), p| {
                    let projection = p[0] * normal[0] + p[1] * normal[1];
                    (lo.min(projection), hi.max(projection))
                })
            };
            let (a0, a1) = interval(left);
            let (b0, b1) = interval(right);
            if a1 <= b0 || b1 <= a0 {
                return false;
            }
        }
    }
    true
}

fn check(
    outer: &[PlanarPolygonVertex<usize>],
    holes: &[Vec<PlanarPolygonVertex<usize>>],
    points: &[[f64; 2]],
    expected_area: f64,
) -> Vec<[usize; 3]> {
    let triangles = triangulate_planar_polygon(outer, holes, options()).unwrap();
    assert_eq!(triangles.len(), points.len() + holes.len() * 2 - 2);
    assert_eq!(area(&triangles, points), expected_area);
    let points = points.iter().copied().map(integer).collect::<Vec<_>>();
    let triangles_as_points = triangles
        .iter()
        .map(|indices| {
            assert!(indices.iter().all(|index| *index < points.len()));
            indices.map(|index| points[index])
        })
        .collect::<Vec<_>>();
    let mut doubled_area = 0;
    for (index, triangle) in triangles_as_points.iter().enumerate() {
        let determinant = cross(triangle[0], triangle[1], triangle[2]);
        assert!(determinant > 0);
        doubled_area += determinant;
        for edge in 0..3 {
            let a = triangle[edge];
            let b = triangle[(edge + 1) % 3];
            for p in points.iter().copied() {
                // 端点重复（含桥两侧、±0）允许；严格位于边内部的输入顶点不允许被跨过。
                let between = (p[0] - a[0]) * (p[0] - b[0]) + (p[1] - a[1]) * (p[1] - b[1]);
                assert!(
                    cross(a, b, p) != 0 || between >= 0,
                    "T 节点 {a:?} {b:?} {p:?}"
                );
            }
        }
        for other in &triangles_as_points[index + 1..] {
            assert!(!positive_overlap(triangle, other), "三角形正面积交叠");
        }
        for hole in holes {
            let hole = hole
                .iter()
                .map(|vertex| integer(vertex.point))
                .collect::<Vec<_>>();
            assert!(!positive_overlap(triangle, &hole), "三角形覆盖孔内部");
        }
    }
    assert_eq!(doubled_area as f64, expected_area * 2.0);
    assert!((0..points.len()).all(|index| triangles.iter().flatten().any(|v| *v == index)));
    triangles
}

fn ring(points: &[[f64; 2]], offset: usize) -> Vec<PlanarPolygonVertex<usize>> {
    points
        .iter()
        .copied()
        .enumerate()
        .map(|(index, point)| PlanarPolygonVertex {
            point,
            payload: offset + index,
        })
        .collect()
}

#[test]
fn polygon_ear_boundary_noncorner_on_diagonal_blocks_ear() {
    let points = [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [2.0, 2.0], [0.0, 4.0]];
    let triangles = check(&ring(&points, 0), &[], &points, 12.0);
    // 顶点 3 位于候选耳 [4,0,1] 的斜边，不能被剪成 T 节点。
    assert!(!triangles.contains(&[4, 0, 1]));
}

#[test]
fn polygon_ear_boundary_bridge_duplicate_corners_are_allowed() {
    let outer_points = [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];
    let hole_points = [[1.0, 1.0], [3.0, 1.0], [3.0, 3.0], [1.0, 3.0]];
    let mut points = outer_points.to_vec();
    points.extend_from_slice(&hole_points);
    check(
        &ring(&outer_points, 0),
        &[ring(&hole_points, 4)],
        &points,
        12.0,
    );
}

#[test]
fn polygon_ear_boundary_collinear_and_two_hole_meshes_are_conforming() {
    let points = [[0.0, 0.0], [2.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];
    check(&ring(&points, 0), &[], &points, 16.0);
    let (outer, holes, points, expected) = cases().pop().unwrap();
    check(&outer, &holes, &points, expected);
    let mut outer_reversed = outer.clone();
    outer_reversed.reverse();
    let mut holes_reversed = holes.clone();
    holes_reversed.reverse();
    for hole in &mut holes_reversed {
        hole.reverse();
    }
    check(&outer_reversed, &holes_reversed, &points, expected);
}
