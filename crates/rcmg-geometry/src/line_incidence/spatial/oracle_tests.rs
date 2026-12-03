//! 原独立Fraction十二例表的冻结输入/预期；无另一求交算法。
use super::*;
#[test]
fn independent_fraction_spatial_points_and_skew() {
    {
        let p = [
            [f32::from_bits(0), f32::from_bits(0), f32::from_bits(0)],
            [
                f32::from_bits(1073741824),
                f32::from_bits(1073741824),
                f32::from_bits(1073741824),
            ],
            [
                f32::from_bits(0),
                f32::from_bits(1073741824),
                f32::from_bits(1065353216),
            ],
            [
                f32::from_bits(1073741824),
                f32::from_bits(0),
                f32::from_bits(1065353216),
            ],
        ];
        let relation = certify_line_incidence_3d_exact_f32([p[0], p[1]], [p[2], p[3]]);
        let LineIncidence3DExact::Point(point) = relation.unwrap() else {
            panic!("true_diagonal_3d");
        };
        assert_eq!(
            point.round_point().unwrap().map(f32::to_bits),
            [1065353216, 1065353216, 1065353216]
        );
        assert_eq!(
            point.round_parameter(0, [0., 1.]).unwrap().to_bits(),
            1056964608
        );
        assert_eq!(
            point.round_parameter(1, [0., 1.]).unwrap().to_bits(),
            1056964608
        );
    }
    {
        let p = [
            [f32::from_bits(0), f32::from_bits(0), f32::from_bits(0)],
            [
                f32::from_bits(1073741824),
                f32::from_bits(1073741824),
                f32::from_bits(0),
            ],
            [
                f32::from_bits(0),
                f32::from_bits(1073741824),
                f32::from_bits(1065353216),
            ],
            [
                f32::from_bits(1073741824),
                f32::from_bits(0),
                f32::from_bits(1065353216),
            ],
        ];
        let relation = certify_line_incidence_3d_exact_f32([p[0], p[1]], [p[2], p[3]]);
        assert!(
            matches!(relation.unwrap(), LineIncidence3DExact::Disjoint),
            "xy_cross_is_skew"
        );
    }
    {
        let p = [
            [f32::from_bits(0), f32::from_bits(0), f32::from_bits(0)],
            [
                f32::from_bits(1073741824),
                f32::from_bits(1073741824),
                f32::from_bits(0),
            ],
            [
                f32::from_bits(0),
                f32::from_bits(1073741824),
                f32::from_bits(897581056),
            ],
            [
                f32::from_bits(1073741824),
                f32::from_bits(0),
                f32::from_bits(897581056),
            ],
        ];
        let relation = certify_line_incidence_3d_exact_f32([p[0], p[1]], [p[2], p[3]]);
        assert!(
            matches!(relation.unwrap(), LineIncidence3DExact::Disjoint),
            "xy_cross_tiny_z_still_not_connection"
        );
    }
    {
        let p = [
            [
                f32::from_bits(0),
                f32::from_bits(1077936128),
                f32::from_bits(0),
            ],
            [
                f32::from_bits(1073741824),
                f32::from_bits(1077936128),
                f32::from_bits(1073741824),
            ],
            [
                f32::from_bits(0),
                f32::from_bits(1077936128),
                f32::from_bits(1073741824),
            ],
            [
                f32::from_bits(1073741824),
                f32::from_bits(1077936128),
                f32::from_bits(0),
            ],
        ];
        let relation = certify_line_incidence_3d_exact_f32([p[0], p[1]], [p[2], p[3]]);
        let LineIncidence3DExact::Point(point) = relation.unwrap() else {
            panic!("xz_plane");
        };
        assert_eq!(
            point.round_point().unwrap().map(f32::to_bits),
            [1065353216, 1077936128, 1065353216]
        );
        assert_eq!(
            point.round_parameter(0, [0., 1.]).unwrap().to_bits(),
            1056964608
        );
        assert_eq!(
            point.round_parameter(1, [0., 1.]).unwrap().to_bits(),
            1056964608
        );
    }
    {
        let p = [
            [
                f32::from_bits(1084227584),
                f32::from_bits(0),
                f32::from_bits(0),
            ],
            [
                f32::from_bits(1084227584),
                f32::from_bits(1073741824),
                f32::from_bits(1073741824),
            ],
            [
                f32::from_bits(1084227584),
                f32::from_bits(0),
                f32::from_bits(1073741824),
            ],
            [
                f32::from_bits(1084227584),
                f32::from_bits(1073741824),
                f32::from_bits(0),
            ],
        ];
        let relation = certify_line_incidence_3d_exact_f32([p[0], p[1]], [p[2], p[3]]);
        let LineIncidence3DExact::Point(point) = relation.unwrap() else {
            panic!("yz_plane");
        };
        assert_eq!(
            point.round_point().unwrap().map(f32::to_bits),
            [1084227584, 1065353216, 1065353216]
        );
        assert_eq!(
            point.round_parameter(0, [0., 1.]).unwrap().to_bits(),
            1056964608
        );
        assert_eq!(
            point.round_parameter(1, [0., 1.]).unwrap().to_bits(),
            1056964608
        );
    }
    {
        let p = [
            [f32::from_bits(0), f32::from_bits(0), f32::from_bits(0)],
            [
                f32::from_bits(0),
                f32::from_bits(0),
                f32::from_bits(1077936128),
            ],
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
            panic!("vertical_z_overlap");
        };
        assert_eq!(
            overlap.ends()[0].round_point().unwrap().map(f32::to_bits),
            [0, 0, 1065353216]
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
            [0, 0, 1073741824]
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
            1065353216
        );
    }
}
