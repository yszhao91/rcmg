//! 真实f32共点双孔：材料覆盖、原payload身份、顺序与借用预算的公开消费者回归。
use rcmg_mesh::{
    PlanarPolygonVertex, PolygonTriangulationOptions, PolygonWorkError, triangulate_planar_polygon,
    triangulate_planar_polygon_with_work,
};

const OUTER: [[u32; 2]; 4] = [
    [3204448232, 3196059616],
    [1056964620, 3196059600],
    [1056964608, 1048576016],
    [3204448260, 1048576016],
];
const UPPER: [[u32; 2]; 3] = [
    [893386752, 889192448],
    [3196059632, 1040187424],
    [1048576024, 1040187424],
];
const LOWER: [[u32; 2]; 3] = [
    [893386752, 889192448],
    [1048576024, 3187670944],
    [3196059632, 3187671008],
];

#[derive(Clone, Debug, PartialEq)]
struct Token {
    original: usize,
    point: [f64; 2],
}
type Vertex = PlanarPolygonVertex<Token>;
fn ring<const N: usize>(bits: [[u32; 2]; N], first: usize) -> Vec<Vertex> {
    bits.into_iter()
        .enumerate()
        .map(|(i, bits)| {
            let point = bits.map(|v| f64::from(f32::from_bits(v)));
            PlanarPolygonVertex {
                point,
                payload: Token {
                    original: first + i,
                    point,
                },
            }
        })
        .collect()
}
fn data() -> (Vec<Vertex>, Vec<Vec<Vertex>>) {
    (ring(OUTER, 0), vec![ring(UPPER, 4), ring(LOWER, 7)])
}
fn cross(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}
// 独立输入shoelace与凸三角形分离轴，不借生产绕数/耳切决定oracle。
fn area(ring: &[Vertex]) -> f64 {
    (0..ring.len())
        .map(|i| {
            let a = ring[i].point;
            let b = ring[(i + 1) % ring.len()].point;
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f64>()
        .abs()
        * 0.5
}
fn overlaps(a: [[f64; 2]; 3], b: [[f64; 2]; 3]) -> bool {
    for (triangle, other) in [(a, b), (b, a)] {
        let direction = cross(triangle[0], triangle[1], triangle[2]).signum();
        for i in 0..3 {
            if other
                .iter()
                .all(|&p| direction * cross(triangle[i], triangle[(i + 1) % 3], p) <= 0.)
            {
                return false;
            }
        }
    }
    true
}
fn check(outer: &[Vertex], holes: &[Vec<Vertex>], tolerance: f64) {
    let triangles = triangulate_planar_polygon(
        outer,
        holes,
        PolygonTriangulationOptions {
            distance_tolerance: tolerance,
        },
    )
    .unwrap();
    let expected = area(outer) - holes.iter().map(|h| area(h)).sum::<f64>();
    let points = triangles
        .iter()
        .map(|t| t.clone().map(|v| v.point))
        .collect::<Vec<_>>();
    let actual = points
        .iter()
        .map(|t| {
            let twice = cross(t[0], t[1], t[2]);
            assert!(twice > 0.);
            twice * 0.5
        })
        .sum::<f64>();
    assert!(
        (actual - expected).abs() < 1.0e-12,
        "actual={actual:.17e} expected={expected:.17e}"
    );
    for (i, t) in points.iter().enumerate() {
        for other in &points[i + 1..] {
            assert!(!overlaps(*t, *other), "输出三角形不能正面积重叠");
        }
        for hole in holes {
            assert_eq!(hole.len(), 3);
            assert!(
                !overlaps(*t, [hole[0].point, hole[1].point, hole[2].point]),
                "孔不能被填充"
            );
        }
        let direction = cross(outer[0].point, outer[1].point, outer[2].point).signum();
        for p in t {
            for edge in 0..outer.len() {
                assert!(
                    direction * cross(outer[edge].point, outer[(edge + 1) % outer.len()].point, *p)
                        >= 0.
                );
            }
        }
    }
    for token in triangles.iter().flatten() {
        assert!(
            outer
                .iter()
                .chain(holes.iter().flatten())
                .any(|v| v.payload == *token),
            "只能克隆原token，不得按坐标替换作者身份"
        );
    }
}

#[test]
fn real_f32_point_touch_holes_keep_material_under_all_34_input_variants() {
    let (outer, holes) = data();
    for tolerance in [
        f64::from(f32::from_bits(929907714)) * 0.01,
        f64::from(1.0e-6_f32) * 0.01,
    ] {
        check(&outer, &[], tolerance);
        check(&outer, &[holes[0].clone()], tolerance);
        check(&outer, &[holes[1].clone()], tolerance);
        for swapped in [false, true] {
            for reverse in [false, true] {
                for rotate in 0..3 {
                    let mut holes = holes.clone();
                    if swapped {
                        holes.swap(0, 1);
                    }
                    for hole in &mut holes {
                        if reverse {
                            hole.reverse();
                        }
                        hole.rotate_left(rotate);
                    }
                    check(&outer, &holes, tolerance);
                }
            }
        }
        let mut reverse = outer.clone();
        reverse.reverse();
        check(&reverse, &holes, tolerance);
        let mut rotated = outer.clone();
        rotated.rotate_left(1);
        check(&rotated, &[holes[1].clone(), holes[0].clone()], tolerance);
    }
}

#[test]
fn separated_holes_and_distinct_payloads_at_the_exact_touch_remain_supported() {
    let (outer, mut holes) = data();
    assert_eq!(holes[0][0].point, holes[1][0].point);
    assert_ne!(holes[0][0].payload.original, holes[1][0].payload.original);
    check(&outer, &holes, 1.0e-10);
    holes[1][0].point[1] -= 1.0 / 1024.;
    holes[1][0].payload.point = holes[1][0].point;
    check(&outer, &holes, 1.0e-10);
}

#[derive(Debug, PartialEq, Eq)]
struct Stop(usize);
#[test]
fn point_touch_every_work_checkpoint_stops_once_without_retry_or_refund() {
    let (outer, holes) = data();
    let options = PolygonTriangulationOptions {
        distance_tolerance: 1.0e-10,
    };
    let mut total = 0;
    triangulate_planar_polygon_with_work(&outer, &holes, options, &mut |amount| {
        assert!(amount > 0);
        total += 1;
        Ok::<_, Stop>(())
    })
    .unwrap();
    for stop in 0..total {
        let mut calls = 0;
        let mut charged = 0usize;
        let mut at_stop = 0;
        let result = triangulate_planar_polygon_with_work(&outer, &holes, options, &mut |amount| {
            assert!(amount > 0);
            let current = calls;
            calls += 1;
            if current == stop {
                at_stop = charged;
                Err(Stop(stop))
            } else {
                charged += amount;
                Ok(())
            }
        });
        assert_eq!(result, Err(PolygonWorkError::Stopped(Stop(stop))));
        assert_eq!(calls, stop + 1);
        assert_eq!(charged, at_stop);
    }
}

#[test]
fn three_holes_share_one_exact_point_in_all_six_orders() {
    fn polygon(points: &[[f64; 2]], first: usize) -> Vec<Vertex> {
        points
            .iter()
            .copied()
            .enumerate()
            .map(|(i, point)| PlanarPolygonVertex {
                point,
                payload: Token {
                    original: first + i,
                    point,
                },
            })
            .collect()
    }
    let outer = polygon(&[[-4., -4.], [4., -4.], [4., 4.], [-4., 4.]], 0);
    let holes = [
        polygon(&[[0., 0.], [-1., 2.], [1., 2.]], 4),
        polygon(&[[0., 0.], [-2., -1.], [-2., 1.]], 7),
        polygon(&[[0., 0.], [1., -2.], [-1., -2.]], 10),
    ];
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        for rotate in 0..3 {
            let mut ordered = order.map(|i| holes[i].clone());
            for hole in &mut ordered {
                hole.rotate_left(rotate);
            }
            check(&outer, &ordered, 1.0e-10);
        }
    }
}
