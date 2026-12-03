//! 普通箱体产品六个分离孔的原f32位值回归；面积/材料覆盖独立核验。
use rcmg_mesh::{PlanarPolygonVertex, PolygonTriangulationOptions, triangulate_planar_polygon};
const OUTER: [[u32; 2]; 4] = [
    [3263299584, 3260809216],
    [1115815936, 3260809216],
    [1115815936, 1113325568],
    [3263299584, 1113325568],
];
const HOLES: &[&[[u32; 2]]] = &[
    &[
        [1114374144, 3259236352],
        [3261857792, 3259236352],
        [3261857792, 1111752704],
        [1114374144, 1111752704],
    ],
    &[
        [3262644224, 3260573286],
        [3262854892, 3260531382],
        [3263033488, 3260412048],
        [3263152822, 3260233452],
        [3263181619, 3260022784],
        [3263152822, 3259812116],
        [3263033488, 3259633520],
        [3262854892, 3259514186],
        [3262644224, 3259472282],
        [3262433556, 3259514186],
        [3262254960, 3259633520],
        [3262135626, 3259812116],
        [3262093722, 3260022784],
        [3262135626, 3260233452],
        [3262254960, 3260412048],
        [3262433556, 3260531381],
    ],
    &[
        [852958323, 3260573286],
        [3209542405, 3260531382],
        [3216904695, 3260412048],
        [3220723376, 3260233452],
        [3221644896, 3260022784],
        [3220723376, 3259812116],
        [3216904694, 3259633520],
        [3209542398, 3259514186],
        [875183270, 3259472282],
        [1062058751, 3259514186],
        [1069421047, 3259633520],
        [1073239730, 3259812116],
        [1074161248, 3260022784],
        [1073239730, 3260233452],
        [1069421050, 3260412048],
        [1062058758, 3260531381],
    ],
    &[
        [1115160576, 3260573286],
        [1114949908, 3260531382],
        [1114771312, 3260412048],
        [1114651978, 3260233452],
        [1114610074, 3260022784],
        [1114651978, 3259812116],
        [1114771312, 3259633520],
        [1114949908, 3259514186],
        [1115160576, 3259472282],
        [1115371244, 3259514186],
        [1115549840, 3259633520],
        [1115669174, 3259812116],
        [1115697971, 3260022784],
        [1115669174, 3260233452],
        [1115549840, 3260412048],
        [1115371244, 3260531381],
    ],
    &[
        [3262644224, 1111988634],
        [3262854892, 1112030538],
        [3263033488, 1112149872],
        [3263152822, 1112328468],
        [3263181619, 1112539136],
        [3263152822, 1112749804],
        [3263033488, 1112928400],
        [3262854892, 1113047734],
        [3262644224, 1113089638],
        [3262433556, 1113047734],
        [3262254960, 1112928400],
        [3262135626, 1112749804],
        [3262093722, 1112539136],
        [3262135626, 1112328468],
        [3262254960, 1112149872],
        [3262433556, 1112030539],
    ],
    &[
        [852958323, 1111988634],
        [3209542405, 1112030538],
        [3216904695, 1112149872],
        [3220723376, 1112328468],
        [3221644896, 1112539136],
        [3220723376, 1112749804],
        [3216904694, 1112928400],
        [3209542398, 1113047734],
        [875183270, 1113089638],
        [1062058751, 1113047734],
        [1069421047, 1112928400],
        [1073239730, 1112749804],
        [1074161248, 1112539136],
        [1073239730, 1112328468],
        [1069421050, 1112149872],
        [1062058758, 1112030539],
    ],
];
type Point = [f64; 2];
fn ring(bits: &[[u32; 2]]) -> Vec<PlanarPolygonVertex<[u32; 2]>> {
    bits.iter()
        .copied()
        .map(|payload| PlanarPolygonVertex {
            point: payload.map(|b| f64::from(f32::from_bits(b))),
            payload,
        })
        .collect()
}
fn cross(a: Point, b: Point, c: Point) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}
fn signed(ring: &[Point]) -> f64 {
    (0..ring.len())
        .map(|i| {
            let a = ring[i];
            let b = ring[(i + 1) % ring.len()];
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f64>()
        * 0.5
}
// 仅用于独立测试的凸域分离轴；输入六孔和outer均严格凸，不生成生产分类或mesh。
fn overlaps(a: &[Point], b: &[Point]) -> bool {
    for (first, second) in [(a, b), (b, a)] {
        let sign = signed(first).signum();
        for i in 0..first.len() {
            if second
                .iter()
                .all(|&p| sign * cross(first[i], first[(i + 1) % first.len()], p) <= 0.)
            {
                return false;
            }
        }
    }
    true
}
fn check(outer: &[[u32; 2]], holes: &[Vec<[u32; 2]>], tolerance: f64) {
    let outer = ring(outer);
    let holes = holes.iter().map(|h| ring(h)).collect::<Vec<_>>();
    let polygon = outer.iter().map(|v| v.point).collect::<Vec<_>>();
    let voids = holes
        .iter()
        .map(|h| h.iter().map(|v| v.point).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let expected = signed(&polygon).abs() - voids.iter().map(|h| signed(h).abs()).sum::<f64>();
    let result = triangulate_planar_polygon(
        &outer,
        &holes,
        PolygonTriangulationOptions {
            distance_tolerance: tolerance,
        },
    )
    .unwrap();
    let triangles = result
        .iter()
        .map(|t| t.map(|bits| bits.map(|b| f64::from(f32::from_bits(b)))))
        .collect::<Vec<_>>();
    let area = triangles
        .iter()
        .map(|t| {
            let a = cross(t[0], t[1], t[2]) * 0.5;
            assert!(a > 0.);
            a
        })
        .sum::<f64>();
    assert!(
        (area - expected).abs() < 1.0e-8,
        "actual={area:.17e} expected={expected:.17e}"
    );
    for (i, triangle) in triangles.iter().enumerate() {
        for other in &triangles[i + 1..] {
            assert!(!overlaps(triangle, other), "三角形不能正面积重叠");
        }
        for hole in &voids {
            assert!(!overlaps(triangle, hole), "不能覆盖真实分离孔");
        }
        for &p in triangle {
            for e in 0..polygon.len() {
                assert!(
                    signed(&polygon).signum()
                        * cross(polygon[e], polygon[(e + 1) % polygon.len()], p)
                        >= 0.
                );
            }
        }
    }
    for token in result.iter().flatten() {
        assert!(
            outer
                .iter()
                .chain(holes.iter().flatten())
                .any(|v| v.payload == *token)
        );
    }
}
#[test]
fn real_housing_six_separate_f32_holes_are_material_in_all_bridge_orders() {
    let tolerance = 65. * f64::from(f32::EPSILON) * 8.;
    for tolerance in [tolerance, 1.0e-10] {
        for variant in 0..4 {
            let mut outer = OUTER.to_vec();
            let mut holes = HOLES.iter().map(|h| h.to_vec()).collect::<Vec<_>>();
            match variant {
                1 => {
                    holes.reverse();
                }
                2 => {
                    outer.reverse();
                    for h in &mut holes {
                        h.reverse();
                    }
                }
                3 => {
                    outer.rotate_left(1);
                    for h in &mut holes {
                        h.rotate_left(1);
                    }
                }
                _ => {}
            }
            check(&outer, &holes, tolerance);
        }
    }
}
