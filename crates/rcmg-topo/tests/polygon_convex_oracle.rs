//! 测试专用Sutherland-Hodgman凸裁剪oracle；独立于生产分割/绕数/边界追踪。
use rcmg_core::XY;
use rcmg_geometry::Polygon2;
use rcmg_topo::BooleanOp;
use rcmg_topo::polygon::*;
fn signed_area(points: &[XY<f64>]) -> f64 {
    points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .map(|(a, b)| a.x * b.y - a.y * b.x)
        .sum::<f64>()
        * 0.5
}
fn cross(a: XY<f64>, b: XY<f64>) -> f64 {
    a.x * b.y - a.y * b.x
}
fn contains(point: XY<f64>, polygon: &[XY<f64>]) -> bool {
    let mut inside = false;
    for (&a, &b) in polygon.iter().zip(polygon.iter().cycle().skip(1)) {
        if (a.y > point.y) != (b.y > point.y)
            && point.x < (b.x - a.x) * (point.y - a.y) / (b.y - a.y) + a.x
        {
            inside = !inside;
        }
    }
    inside
}
fn convex_clip(mut subject: Vec<XY<f64>>, clip: &[XY<f64>]) -> Vec<XY<f64>> {
    for (&a, &b) in clip.iter().zip(clip.iter().cycle().skip(1)) {
        let mut output = Vec::new();
        let line = b - a;
        for (&p, &q) in subject.iter().zip(subject.iter().cycle().skip(1)) {
            let left = cross(line, p - a);
            let right = cross(line, q - a);
            if left >= 0. {
                output.push(p);
            }
            if (left >= 0.) != (right >= 0.) {
                output.push(p + (q - p) * (left / (left - right)));
            }
        }
        subject = output;
    }
    subject
}
#[test]
fn convex_boolean_areas_match_independent_clipping_and_set_identities() {
    let mut seed = 0xba5e1234u64;
    let mut random = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((seed >> 32) as u32) as f64 / u32::MAX as f64
    };
    for case in 0..96 {
        let mut make = |count| {
            let radius = random() * 2. + 0.2;
            let phase = random() * 6.;
            let x = random() * 2. - 1.;
            let y = random() * 2. - 1.;
            (0..count)
                .map(|i| {
                    let t = i as f64 / count as f64 * core::f64::consts::TAU + phase;
                    XY::new(x + radius * t.cos(), y + radius * t.sin())
                })
                .collect::<Vec<_>>()
        };
        let a = make(case % 11 + 3);
        let b = make(case % 7 + 3);
        let ab = signed_area(&convex_clip(a.clone(), &b));
        let aa = signed_area(&a);
        let bb = signed_area(&b);
        for (op, expected) in [
            (BooleanOp::Union, aa + bb - ab),
            (BooleanOp::Intersection, ab),
            (BooleanOp::Difference, aa - ab),
            (BooleanOp::SymmetricDifference, aa + bb - 2. * ab),
        ] {
            let output = polygon_boolean(
                &[Polygon2::new(a.clone())],
                &[Polygon2::new(b.clone())],
                op,
                Default::default(),
            )
            .unwrap_or_else(|e| panic!("case {case} {op:?}: {e:?}\n{a:?}\n{b:?}"));
            let measured = output.area_m2().unwrap();
            assert!(
                (measured - expected).abs() < 1e-8,
                "case {case} {op:?}: {measured} != {expected}"
            );
            for x in -4..=4 {
                for y in -4..=4 {
                    let p = XY::new(x as f64 + 0.123456789, y as f64 + 0.27182818);
                    let (aa, bb) = (contains(p, &a), contains(p, &b));
                    let expected = match op {
                        BooleanOp::Union => aa || bb,
                        BooleanOp::Intersection => aa && bb,
                        BooleanOp::Difference => aa && !bb,
                        BooleanOp::SymmetricDifference => aa != bb,
                    };
                    let actual = output.regions.iter().any(|r| {
                        contains(p, &r.outer.polygon.vertices)
                            && !r.holes.iter().any(|h| contains(p, &h.polygon.vertices))
                    });
                    assert_eq!(actual, expected, "case {case}, {op:?}, query {p:?}");
                }
            }
        }
    }
}
