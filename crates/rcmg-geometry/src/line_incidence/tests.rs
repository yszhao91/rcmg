//! 真关系、参数包围与独立Fraction原件；不镜像求交算法。
use super::*;
use crate::point_distance::{
    PointDistanceRelation as Relation, classify_interval_point_distance, line_point_interval_f32,
    plane_point_interval_f32,
};
use rcmg_core::XYZ;

#[test]
fn certified_line_incidence_has_exact_near_miss_overlap_and_endpoint_policies() {
    let a = [[0., 0.], [1., 0.]];
    for b in [
        [[0., 1e-6], [1., 1e-6]],
        [
            [f32::from_bits(1.0f32.to_bits() + 8), -1.],
            [f32::from_bits(1.0f32.to_bits() + 8), 1.],
        ],
    ] {
        assert_eq!(
            certify_line_incidence_f32(a, b),
            Ok(LineIncidence::Disjoint)
        );
    }
    assert_eq!(
        certify_line_incidence_f32(a, [[0.5, 0.], [2., 0.]]),
        Ok(LineIncidence::Overlap)
    );
    let LineIncidence::Point(hit) = certify_line_incidence_f32(a, [[1., 0.], [1., 1.]]).unwrap()
    else {
        panic!()
    };
    assert_eq!(hit.parameters, [scalar(1.), scalar(0.)]);
    for b in [
        [[0., 0.]; 2],
        [[f32::NAN, 0.], [1., 0.]],
        [[0., 0.], [f32::INFINITY, 1.]],
    ] {
        assert_eq!(
            certify_line_incidence_f32(a, b),
            Err(LineIncidenceError::InvalidInput)
        );
    }
}

#[test]
fn line_plane_interval_distance_keeps_units_and_uncertain_is_not_within() {
    let a = XYZ::new(0., 0., 0.);
    let b = XYZ::new(3., 0., 0.);
    let exact = line_point_interval_f32(a, b, Interval64::new(1. / 3., 1. / 3.).unwrap()).unwrap();
    let p = XYZ::new(1., 0., 0.);
    assert_eq!(
        classify_interval_point_distance(exact, p, 1e-5),
        Ok(Relation::Within)
    );
    assert_ne!(
        classify_interval_point_distance(exact, p, 0.),
        Ok(Relation::Within)
    );
    let broad = [Interval64::new(0., 2.).unwrap(), scalar(0.), scalar(0.)];
    assert_eq!(
        classify_interval_point_distance(broad, p, 0.5),
        Ok(Relation::Uncertain)
    );
    assert!(classify_interval_point_distance(exact, p, f32::NAN).is_err());
    let world = plane_point_interval_f32(
        a,
        XYZ::new(-2., 0., 0.),
        XYZ::new(0., 3., 0.),
        [scalar(0.5), scalar(0.5)],
    )
    .unwrap();
    assert_eq!(
        classify_interval_point_distance(world, XYZ::new(-1., 1.5, 0.), 1e-5),
        Ok(Relation::Within)
    );
}

#[test]
fn fractional_reference_96_cases_certify_true_point_native_storage_and_all_22_excesses() {
    let mut counts = [0usize; 2];
    for (row, line) in include_str!("tests/reference.tsv").lines().enumerate() {
        let words = line.split('\t').collect::<alloc::vec::Vec<_>>();
        let bits = |at: usize| u32::from_str_radix(words[at], 16).unwrap();
        let f = |at: usize| f32::from_bits(bits(at));
        let bracket = |at: usize| {
            Interval64::new(
                f64::from_bits(u64::from_str_radix(words[at], 16).unwrap()),
                f64::from_bits(u64::from_str_radix(words[at + 1], 16).unwrap()),
            )
            .unwrap()
        };
        let a = [[f(0), f(1)], [f(2), f(3)]];
        let b = [[f(4), f(5)], [f(6), f(7)]];
        let LineIncidence::Point(hit) = certify_line_incidence_f32(a, b).unwrap() else {
            panic!("row {row}")
        };
        for (actual, at) in [
            (hit.parameters[0], 8),
            (hit.parameters[1], 10),
            (hit.point[0], 12),
            (hit.point[1], 14),
        ] {
            let expected = bracket(at);
            assert!(
                actual.lower() <= expected.lower() && actual.upper() >= expected.upper(),
                "row {row} interval {at}"
            );
        }
        let point = XYZ::new(f(16), f(17), 0.);
        let range = [f(18), f(19)];
        let zero = scalar(0.);
        let mut accepted = true;
        for (which, line) in [a, b].into_iter().enumerate() {
            let native =
                scalar(range[0]) + (scalar(range[1]) - scalar(range[0])) * hit.parameters[which];
            let stored = f(20 + which);
            assert_eq!(
                (native.lower() as f32).to_bits(),
                stored.to_bits(),
                "row {row}"
            );
            assert_eq!(
                (native.upper() as f32).to_bits(),
                stored.to_bits(),
                "row {row}"
            );
            // 独立原件直接给原native支撑点，不从待测核反算。
            let at = 22 + which * 4;
            let first = XYZ::new(f(at), f(at + 1), 0.);
            let last = XYZ::new(f(at + 2), f(at + 3), 0.);
            for parameter in [native, scalar(stored)] {
                let p = line_point_interval_f32(first, last, parameter).unwrap();
                accepted &= classify_interval_point_distance(p, point, f32::from_bits(0x3727c5ac))
                    .unwrap()
                    == Relation::Within;
            }
            assert_ne!(line[0], line[1]);
        }
        let truth = [hit.point[0], hit.point[1], zero];
        accepted &= classify_interval_point_distance(truth, point, f32::from_bits(0x3727c5ac))
            .unwrap()
            == Relation::Within;
        let expected = words[30] == "1";
        assert_eq!(accepted, expected, "row {row}");
        counts[usize::from(accepted)] += 1;
    }
    assert_eq!(counts, [22, 74]);
}
