//! 同一选择体在不同世界尺度的手算分类；不依赖旧阈值生成期望。
use super::*;

fn cube(center: XYZ<f32>, half: f32) -> [XYZ<f32>; 8] {
    [
        [-1., -1., -1.],
        [1., -1., -1.],
        [1., 1., -1.],
        [-1., 1., -1.],
        [-1., -1., 1.],
        [1., -1., 1.],
        [1., 1., 1.],
        [-1., 1., 1.],
    ]
    .map(|p| center + XYZ::new(p[0], p[1], p[2]) * half)
}

#[test]
fn convex_volume_keeps_classification_when_world_scale_changes() {
    for exponent in [-80, -20, 0, 20, 80] {
        let half = 2_f32.powi(exponent);
        let corners = cube(XYZ::ZERO, half);
        let frozen = corners;
        let volume = ConvexVolume::from_corners(corners).unwrap();
        assert_eq!(*volume.corners(), frozen);
        assert!(volume.contains_point(XYZ::ZERO, 0.));
        assert!(!volume.contains_point(XYZ::new(2. * half, 0., 0.), 0.));
        assert_eq!(
            volume.classify_aabb(&AABB::from_points(&cube(XYZ::ZERO, half * 0.5)), 0.),
            ConvexVolumeRelation::Inside
        );
        assert_eq!(
            volume.classify_aabb(
                &AABB::from_points(&cube(XYZ::new(3. * half, 0., 0.), half * 0.5)),
                0.
            ),
            ConvexVolumeRelation::Outside
        );
        assert_eq!(
            volume.classify_aabb(
                &AABB::from_points(&cube(XYZ::new(half, 0., 0.), half * 0.5)),
                0.
            ),
            ConvexVolumeRelation::Intersecting
        );
        assert!(volume.intersects_segment(
            XYZ::new(-2. * half, 0., 0.),
            XYZ::new(2. * half, 0., 0.),
            0.
        ));
        assert!(!volume.intersects_segment(
            XYZ::new(-2. * half, 2. * half, 0.),
            XYZ::new(2. * half, 2. * half, 0.),
            0.
        ));
        for plane in volume.planes() {
            assert!(finite(plane.normal) && plane.offset.is_finite());
            assert!((plane.normal.length() - 1.).abs() <= 2. * f32::EPSILON);
        }
    }
}

#[test]
fn large_finite_corners_do_not_overflow_the_center_or_face_cross_product() {
    let coordinate = 2_f32.powi(126);
    let half = 2_f32.powi(104);
    let center = XYZ::new(coordinate, coordinate, coordinate);
    let corners = cube(center, half);
    assert!(corners.iter().all(|p| finite(*p)));
    // 原f32的8点求和会溢出；真实中心与输出轴平面都仍可用f32表示。
    assert!(
        !corners
            .iter()
            .copied()
            .fold(XYZ::ZERO, |a, b| a + b)
            .x
            .is_finite()
    );
    let volume = ConvexVolume::from_corners(corners).unwrap();
    assert!(volume.contains_point(center, 0.));
    assert!(!volume.contains_point(XYZ::new(coordinate + 2. * half, coordinate, coordinate), 0.));
}

#[test]
fn true_zero_nonfinite_and_unrepresentable_plane_output_remain_errors() {
    assert_eq!(
        ConvexVolume::from_corners([XYZ::ZERO; 8]),
        Err(ConvexVolumeError)
    );
    let mut flat = cube(XYZ::ZERO, 1.);
    for point in &mut flat {
        point.z = 0.;
    }
    assert_eq!(ConvexVolume::from_corners(flat), Err(ConvexVolumeError));
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut corners = cube(XYZ::ZERO, 1.);
        corners[0].x = bad;
        assert_eq!(ConvexVolume::from_corners(corners), Err(ConvexVolumeError));
    }
    // x+y+z=2*MAX，单位法向的offset为-2*MAX/sqrt(3)，现DTO不能有限存储。
    let m = f32::MAX;
    assert_eq!(
        oriented_plane(
            XYZ::new(m, m, 0.),
            XYZ::new(m, 0., m),
            XYZ::new(0., m, m),
            XYZ::new(0_f64, 0., 0.)
        ),
        Err(ConvexVolumeError)
    );
}

#[test]
fn certified_noncollinear_extreme_cancellation_remains_an_explicit_rejection() {
    let a = XYZ::new(f32::MAX, f32::MAX, 0.);
    let b = XYZ::ZERO;
    let c = XYZ::new(f32::from_bits(1), f32::from_bits(2), 0.);
    let sign = crate::orient2d_sign(
        [f64::from(a.x), f64::from(a.y)],
        [0., 0.],
        [f64::from(c.x), f64::from(c.y)],
    )
    .unwrap()
    .sign;
    assert_ne!(sign, crate::PredicateSign::Zero);
    // 原输入真非共线，但本宽标量幅值构造仍可消去。不能用符号伪造可靠单位法向。
    assert_eq!(
        (wide(b) - wide(a)).cross(wide(c) - wide(a)),
        XYZ::<f64>::ZERO
    );
    assert_eq!(
        oriented_plane(a, b, c, XYZ::new(0_f64, 0., 1.)),
        Err(ConvexVolumeError)
    );
}

#[test]
fn segment_clip_keeps_near_corner_exclusion_across_scales() {
    // 负控：进入x>=-h要求t>=1/2，保持y<=h要求t<=1/3，没有公共t。
    // 正控：终点改(0,h/2,0)，x入界后直到终点都在体内。
    for exponent in [-80, -40, -20, 0, 20, 80] {
        let h = 2_f32.powi(exponent);
        let volume = ConvexVolume::from_corners(cube(XYZ::ZERO, h)).unwrap();
        let start = XYZ::new(-2. * h, 0., 0.);
        assert!(!volume.intersects_segment(start, XYZ::new(0., 3. * h, 0.), 0.));
        assert!(!volume.intersects_segment(XYZ::new(0., 3. * h, 0.), start, 0.));
        assert!(volume.intersects_segment(start, XYZ::new(0., h * 0.5, 0.), 0.));
    }
    // 旧公共库也能直接复现：单位盒通过构造，零offset角点附近的真实微线段被EPS误选。
    let unit = ConvexVolume::from_corners(cube(XYZ::new(0.5, 0.5, 0.5), 0.5)).unwrap();
    for exponent in [-80, -40, -20] {
        let h = 2_f32.powi(exponent);
        let start = XYZ::new(-h, h, 0.5);
        assert!(!unit.intersects_segment(start, XYZ::new(h, -2. * h, 0.5), 0.));
        assert!(unit.intersects_segment(start, XYZ::new(h, h * 0.5, 0.5), 0.));
    }
    assert!(!unit.intersects_segment(XYZ::new(f32::NAN, 0., 0.), XYZ::ZERO, 0.));
}
