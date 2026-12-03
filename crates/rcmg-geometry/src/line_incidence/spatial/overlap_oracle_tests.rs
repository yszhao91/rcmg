//! 原独立Fraction十二例表的冻结输入/预期；无另一求交算法。
use super::*;
#[test]
fn independent_fraction_spatial_overlap_and_endpoints() {
    {
        let p = [
            [
                f32::from_bits(0),
                f32::from_bits(0),
                f32::from_bits(1077936128),
            ],
            [f32::from_bits(0), f32::from_bits(0), f32::from_bits(0)],
            [
                f32::from_bits(0),
                f32::from_bits(0),
                f32::from_bits(1065353216),
            ],
            [
                f32::from_bits(0),
                f32::from_bits(0),
                f32::from_bits(1073741824),
            ],
        ];
        let relation = certify_line_incidence_3d_exact_f32([p[0], p[1]], [p[2], p[3]]);
        let LineIncidence3DExact::Overlap(overlap) = relation.unwrap() else {
            panic!("reversed_overlap");
        };
        assert_eq!(
            overlap.ends()[0].round_point().unwrap().map(f32::to_bits),
            [0, 0, 1073741824]
        );
        assert_eq!(
            overlap.ends()[0]
                .round_parameter(0, [0., 1.])
                .unwrap()
                .to_bits(),
            1051372203
        );
        assert_eq!(
            overlap.ends()[0]
                .round_parameter(1, [0., 1.])
                .unwrap()
                .to_bits(),
            1065353216
        );
        assert_eq!(
            overlap.ends()[1].round_point().unwrap().map(f32::to_bits),
            [0, 0, 1065353216]
        );
        assert_eq!(
            overlap.ends()[1]
                .round_parameter(0, [0., 1.])
                .unwrap()
                .to_bits(),
            1059760811
        );
        assert_eq!(
            overlap.ends()[1]
                .round_parameter(1, [0., 1.])
                .unwrap()
                .to_bits(),
            0
        );
    }
    {
        let p = [
            [f32::from_bits(0), f32::from_bits(0), f32::from_bits(0)],
            [
                f32::from_bits(1077936128),
                f32::from_bits(0),
                f32::from_bits(0),
            ],
            [
                f32::from_bits(0),
                f32::from_bits(0),
                f32::from_bits(1065353216),
            ],
            [
                f32::from_bits(1077936128),
                f32::from_bits(0),
                f32::from_bits(1065353216),
            ],
        ];
        let relation = certify_line_incidence_3d_exact_f32([p[0], p[1]], [p[2], p[3]]);
        assert!(
            matches!(relation.unwrap(), LineIncidence3DExact::Disjoint),
            "same_xy_distinct_parallel"
        );
    }
    {
        let p = [
            [f32::from_bits(0), f32::from_bits(0), f32::from_bits(0)],
            [
                f32::from_bits(1065353216),
                f32::from_bits(1065353216),
                f32::from_bits(1065353216),
            ],
            [
                f32::from_bits(1073741824),
                f32::from_bits(0),
                f32::from_bits(1065353216),
            ],
            [
                f32::from_bits(1073741824),
                f32::from_bits(1082130432),
                f32::from_bits(1065353216),
            ],
        ];
        let relation = certify_line_incidence_3d_exact_f32([p[0], p[1]], [p[2], p[3]]);
        assert!(
            matches!(relation.unwrap(), LineIncidence3DExact::Disjoint),
            "finite_ranges_do_not_reach"
        );
    }
    {
        let p = [
            [f32::from_bits(0), f32::from_bits(0), f32::from_bits(0)],
            [
                f32::from_bits(1065353216),
                f32::from_bits(1073741824),
                f32::from_bits(1077936128),
            ],
            [
                f32::from_bits(1065353216),
                f32::from_bits(1073741824),
                f32::from_bits(1077936128),
            ],
            [
                f32::from_bits(1065353216),
                f32::from_bits(1077936128),
                f32::from_bits(1082130432),
            ],
        ];
        let relation = certify_line_incidence_3d_exact_f32([p[0], p[1]], [p[2], p[3]]);
        let LineIncidence3DExact::Point(point) = relation.unwrap() else {
            panic!("shared_endpoint");
        };
        assert_eq!(
            point.round_point().unwrap().map(f32::to_bits),
            [1065353216, 1073741824, 1077936128]
        );
        assert_eq!(
            point.round_parameter(0, [0., 1.]).unwrap().to_bits(),
            1065353216
        );
        assert_eq!(point.round_parameter(1, [0., 1.]).unwrap().to_bits(), 0);
    }
    {
        let p = [
            [f32::from_bits(0), f32::from_bits(0), f32::from_bits(0)],
            [
                f32::from_bits(1077936128),
                f32::from_bits(1086324736),
                f32::from_bits(1091567616),
            ],
            [
                f32::from_bits(1065353216),
                f32::from_bits(1073741824),
                f32::from_bits(1077936128),
            ],
            [
                f32::from_bits(1082130432),
                f32::from_bits(1090519040),
                f32::from_bits(1094713344),
            ],
        ];
        let relation = certify_line_incidence_3d_exact_f32([p[0], p[1]], [p[2], p[3]]);
        let LineIncidence3DExact::Overlap(overlap) = relation.unwrap() else {
            panic!("partial_diagonal_overlap");
        };
        assert_eq!(
            overlap.ends()[0].round_point().unwrap().map(f32::to_bits),
            [1065353216, 1073741824, 1077936128]
        );
        assert_eq!(
            overlap.ends()[0]
                .round_parameter(0, [0., 1.])
                .unwrap()
                .to_bits(),
            1051372203
        );
        assert_eq!(
            overlap.ends()[0]
                .round_parameter(1, [0., 1.])
                .unwrap()
                .to_bits(),
            0
        );
        assert_eq!(
            overlap.ends()[1].round_point().unwrap().map(f32::to_bits),
            [1077936128, 1086324736, 1091567616]
        );
        assert_eq!(
            overlap.ends()[1]
                .round_parameter(0, [0., 1.])
                .unwrap()
                .to_bits(),
            1065353216
        );
        assert_eq!(
            overlap.ends()[1]
                .round_parameter(1, [0., 1.])
                .unwrap()
                .to_bits(),
            1059760811
        );
    }
    {
        let p = [
            [
                f32::from_bits(1065353216),
                f32::from_bits(1065353216),
                f32::from_bits(1065353216),
            ],
            [
                f32::from_bits(1065353216),
                f32::from_bits(1065353216),
                f32::from_bits(1065353216),
            ],
            [f32::from_bits(0), f32::from_bits(0), f32::from_bits(0)],
            [
                f32::from_bits(1073741824),
                f32::from_bits(1073741824),
                f32::from_bits(1073741824),
            ],
        ];
        let relation = certify_line_incidence_3d_exact_f32([p[0], p[1]], [p[2], p[3]]);
        assert!(
            matches!(relation, Err(Error::InvalidInput)),
            "collapsed_segment"
        );
    }
}
