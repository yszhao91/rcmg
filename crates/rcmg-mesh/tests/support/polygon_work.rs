//! 同一批原公开入口数据；只有测试夹具与独立面积和。
use rcmg_mesh::{PlanarPolygonVertex, PolygonTriangulationOptions};

pub type Ring = Vec<PlanarPolygonVertex<usize>>;
pub type Case = (Ring, Vec<Ring>, Vec<[f64; 2]>, f64);

pub fn options() -> PolygonTriangulationOptions {
    PolygonTriangulationOptions {
        distance_tolerance: 1.0e-10,
    }
}

fn ring(points: &[[f64; 2]], offset: usize) -> Ring {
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

pub fn cases() -> Vec<Case> {
    let triangle = vec![[0.0, 0.0], [2.0, 0.0], [0.0, 2.0]];
    let square = vec![[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];
    let outer = vec![[-4.0, -4.0], [4.0, -4.0], [4.0, 4.0], [-4.0, 4.0]];
    // 两孔rightmost相等，且同时保留原±0。没有零归一化或替代排序。
    let first = vec![[-2.0, -3.0], [0.0, -3.0], [-0.0, -2.0], [-2.0, -2.0]];
    let second = vec![[-2.0, 1.0], [0.0, 1.0], [-0.0, 2.0], [-2.0, 2.0]];
    let mut points = outer.clone();
    points.extend_from_slice(&first);
    points.extend_from_slice(&second);
    vec![
        (ring(&triangle, 0), vec![], triangle, 2.0),
        (ring(&square, 0), vec![], square, 4.0),
        (
            ring(&outer, 0),
            vec![ring(&first, 4), ring(&second, 8)],
            points,
            60.0,
        ),
    ]
}

pub fn area(triangles: &[[usize; 3]], points: &[[f64; 2]]) -> f64 {
    triangles
        .iter()
        .map(|triangle| {
            let [a, b, c] = triangle.map(|index| points[index]);
            let doubled = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            assert!(doubled > 0.0);
            doubled * 0.5
        })
        .sum()
}
