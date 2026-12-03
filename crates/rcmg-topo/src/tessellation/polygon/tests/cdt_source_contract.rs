//! 原Topo来源消费者的独立多孔验收；不以三角次序定义材料或来源。
use super::*;
use alloc::collections::BTreeMap;

fn ring(points: Vec<[f32; 2]>, first_edge: usize) -> Vec<Vertex> {
    points
        .into_iter()
        .enumerate()
        .map(|(index, uv)| Vertex {
            uv,
            world: XYZ::new(uv[0] + 10., uv[1] - 20., 3.),
            boundary_edge: Some(EdgeId(first_edge + index)),
        })
        .collect()
}

fn key(point: XYZ<f32>) -> [u32; 3] {
    [point.x.to_bits(), point.y.to_bits(), point.z.to_bits()]
}

#[test]
fn eight_hole_source_consumer_preserves_each_boundary_and_material_domain() {
    for reverse in [false, true] {
        // 正短共线边有自己的作者EdgeId，不能被CDT或清理过程静默合并。
        let mut outline = vec![[0., 0.], [1. / 64., 0.], [64., 0.], [64., 32.], [0., 32.]];
        if reverse {
            outline.reverse();
        }
        let outer = ring(outline, 0);
        let centers = [8., 24.]
            .into_iter()
            .flat_map(|y| [8., 20., 32., 44.].map(|x| [x, y]))
            .collect::<Vec<_>>();
        let holes = centers
            .iter()
            .enumerate()
            .map(|(index, &[x, y])| {
                let mut points = vec![
                    [x - 2., y - 2.],
                    [x + 2., y - 2.],
                    [x + 2., y + 2.],
                    [x - 2., y + 2.],
                ];
                if reverse {
                    points.reverse();
                }
                ring(points, 5 + index * 4)
            })
            .collect::<Vec<_>>();
        let mut expected = BTreeMap::new();
        for boundary in core::iter::once(&outer).chain(holes.iter()) {
            for (index, vertex) in boundary.iter().enumerate() {
                expected.insert(
                    vertex.boundary_edge.unwrap(),
                    [
                        key(vertex.world),
                        key(boundary[(index + 1) % boundary.len()].world),
                    ],
                );
            }
        }
        let triangles = triangulate_with_sources::<MetricBoundary, _>(outer, holes, &mut |_| {
            Ok::<(), core::convert::Infallible>(())
        })
        .unwrap();
        assert_eq!(triangles.len(), 37 + 2 * 8 - 2);
        let mut area = 0.0_f64;
        let mut sources = BTreeMap::<EdgeId, usize>::new();
        let mut internal = BTreeMap::<[[u32; 3]; 2], (usize, i32)>::new();
        for triangle in triangles {
            let [a, b, c] = triangle.vertices;
            let twice = f64::from(b.x - a.x) * f64::from(c.y - a.y)
                - f64::from(b.y - a.y) * f64::from(c.x - a.x);
            assert!(twice > 0.0, "每片必须沿同工作平面CCW");
            area += twice * 0.5;
            let center = [
                (f64::from(a.x) + f64::from(b.x) + f64::from(c.x)) / 3. - 10.,
                (f64::from(a.y) + f64::from(b.y) + f64::from(c.y)) / 3. + 20.,
            ];
            assert!((0.0..=64.0).contains(&center[0]) && (0.0..=32.0).contains(&center[1]));
            for &[x, y] in &centers {
                assert!(
                    (center[0] - f64::from(x)).abs() >= 2.
                        || (center[1] - f64::from(y)).abs() >= 2.,
                    "不能填充孔洞"
                );
            }
            for side in 0..3 {
                let mut ends = [
                    key(triangle.vertices[side]),
                    key(triangle.vertices[(side + 1) % 3]),
                ];
                assert_eq!(triangle.vertices[side].z, 3.);
                if let Some(source) = triangle.edge_source(side) {
                    let original = expected.get(&source).expect("不能产生新作者EdgeId");
                    assert!(ends == *original || ends == [original[1], original[0]]);
                    *sources.entry(source).or_default() += 1;
                } else {
                    let orientation = if ends[0] < ends[1] { 1 } else { -1 };
                    ends.sort_unstable();
                    let entry = internal.entry(ends).or_default();
                    entry.0 += 1;
                    entry.1 += orientation;
                }
            }
        }
        assert_eq!(area, 64. * 32. - 8. * 4. * 4.);
        assert_eq!(sources.len(), expected.len());
        assert!(sources.values().all(|count| *count == 1));
        assert!(
            internal.values().all(|pair| *pair == (2, 0)),
            "内边必须成对反向且不冒充作者边"
        );
    }
}
