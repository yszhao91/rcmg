//! 独立true面积合同；原Fraction微环真RN165，canonical164不能替代。
use crate::line_incidence::{LineIncidenceExact, certify_line_incidence_exact_f32};
use crate::{LineAreaError, oriented_line_area_interval};
use rcmg_scalar::Interval64 as I;

fn point(p: [f64; 2]) -> [I; 2] {
    p.map(|x| I::point(x).unwrap())
}
fn measure(points: &[[I; 2]]) -> I {
    oriented_line_area_interval(
        points
            .iter()
            .copied()
            .zip(points.iter().copied().cycle().skip(1))
            .take(points.len()),
    )
    .unwrap()
}
fn same_report(area: I, bits: u32) {
    assert!(!area.contains_zero());
    assert_eq!((area.lower() as f32).to_bits(), bits);
    assert_eq!((area.upper() as f32).to_bits(), bits);
}

#[test]
fn frozen_true_micro_triangle_bounds_report_165_instead_of_canonical_164() {
    // 最窄f64参考界来自独立Fraction；不是生产Evidence输出的假替身。
    let points = [
        point([-4.172325134277344e-7, -3.2782554626464844e-7]),
        [
            I::new(2.3841795382678748e-7, 2.384179538267875e-7).unwrap(),
            I::point(0.).unwrap(),
        ],
        [
            I::new(-1.0728832933184511e-6, -1.072883293318451e-6).unwrap(),
            I::point(0.).unwrap(),
        ],
    ];
    same_report(measure(&points), 712114165);
    let reversed = [points[2], points[1], points[0]];
    same_report(measure(&reversed), 712114165 | 0x80000000);
}

#[test]
fn actual_original_evidence_bounds_preserve_the_same_true_micro_area() {
    let curve = |p: [[u32; 2]; 2]| p.map(|v| v.map(f32::from_bits));
    let edge14 = curve([[3196059664, 1040187360], [3034578944, 3031433216]]);
    let edge15 = curve([[3034578944, 3031433216], [1048576016, 1040187408]]);
    let x = point(edge14[1].map(f64::from));
    for reverse in [false, true] {
        let mut stroke = [[-1.5, 0.], [1.5, 0.]];
        if reverse {
            stroke.reverse();
        }
        let bounds = |line| {
            let LineIncidenceExact::Point(evidence) =
                certify_line_incidence_exact_f32(line, stroke).unwrap()
            else {
                panic!()
            };
            evidence.point_bounds()
        };
        // 原oldX scalar、原两条相邻Line×原stroke的真实证书，不从RN节点回造区间。
        same_report(measure(&[x, bounds(edge15), bounds(edge14)]), 712114165);
    }
}

#[test]
fn oriented_area_translates_scales_and_combines_closed_hole_boundaries() {
    let original = [[0., 0.], [2., 0.], [2., 1.], [0., 1.]];
    for scale in [1., 2_f64.powi(-10)] {
        for offset in [[0., 0.], [1048576., -1048576.]] {
            let p = original.map(|v| point([v[0] * scale + offset[0], v[1] * scale + offset[1]]));
            same_report(measure(&p), ((2. * scale * scale) as f32).to_bits());
        }
    }
    let outer = original.map(point);
    let hole = [[0.5, 0.25], [0.5, 0.75], [1.5, 0.75], [1.5, 0.25]].map(point);
    let ring = |p: [[I; 2]; 4]| (0..4).map(move |i| (p[i], p[(i + 1) % 4]));
    same_report(
        oriented_line_area_interval(ring(outer).chain(ring(hole))).unwrap(),
        1.5_f32.to_bits(),
    );
}

#[test]
fn uncertain_sign_and_nonzero_underflow_do_not_authorize_a_nonzero_f32_report() {
    let ambiguous = [
        point([-1., 0.]),
        point([1., 0.]),
        [I::point(0.).unwrap(), I::new(-1., 1.).unwrap()],
    ];
    assert!(measure(&ambiguous).contains_zero());
    let s = 2_f64.powi(-100);
    let tiny = measure(&[point([0., 0.]), point([s, 0.]), point([0., s])]);
    assert!(tiny.lower() > 0. && tiny.upper().is_finite());
    assert_eq!(tiny.lower() as f32, 0.);
    assert_eq!(tiny.upper() as f32, 0.);
    // 该真正正面积只说明f32报告不足，Topo应显式拒绝，不能删环/伪报0完成。
    let invalid = [I::entire(), I::point(0.).unwrap()];
    assert_eq!(
        oriented_line_area_interval([(invalid, point([0., 0.]))]),
        Err(LineAreaError::NonFiniteInput)
    );
    assert_eq!(
        oriented_line_area_interval([
            (point([0., 0.]), point([f64::MAX, 0.])),
            (point([f64::MAX, 0.]), point([0., f64::MAX])),
            (point([0., f64::MAX]), point([0., 0.])),
        ]),
        Err(LineAreaError::NumericRange)
    );
}
