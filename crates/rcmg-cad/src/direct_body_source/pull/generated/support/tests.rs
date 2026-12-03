//! 无限carrier精确资格与真折痕/偏轴/radius负控；不拿容差抹掉真实分割。
use super::*;
fn surface(center: XYZ<f32>, direction: XYZ<f32>) -> SurfaceGeometry {
    SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::CircularArc {
            center,
            normal: XYZ::new(0., 0., 1.),
            reference_direction: XYZ::new(1., 0., 0.),
            radius: 2.,
            start_angle: 0.,
            end_angle: core::f32::consts::TAU,
        },
        direction,
    }
}
#[test]
fn periodic_support_preserves_scale_reverse_and_oblique_axis_but_not_true_folds_or_nearby_carriers()
{
    let a = surface(XYZ::ZERO, XYZ::new(0., 0., 1.));
    for (center, direction, expected) in [
        (XYZ::new(0., 0., 1.), XYZ::new(0., 0., 0.5), Some(true)),
        (XYZ::new(0., 0., 1.), XYZ::new(0., 0., -0.25), Some(false)),
        (
            XYZ::new(f32::from_bits(1), 0., 1.),
            XYZ::new(0., 0., 0.5),
            None,
        ),
        (
            XYZ::new(0., 0., 1.),
            XYZ::new(f32::from_bits(1), 0., 0.5),
            None,
        ),
    ] {
        assert_eq!(same_support(&a, &surface(center, direction)), expected);
    }
    let oblique = surface(XYZ::new(32., -16., 8.), XYZ::new(0.5, 0., 2.));
    assert_eq!(
        same_support(
            &oblique,
            &surface(XYZ::new(32.5, -16., 10.), XYZ::new(0.25, 0., 1.))
        ),
        Some(true)
    );
    assert_eq!(
        same_support(
            &oblique,
            &surface(XYZ::new(32.5, -16., 10.), XYZ::new(0., 0., 1.))
        ),
        None
    );
    let mut other = a.clone();
    if let SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::CircularArc { radius, .. },
        ..
    } = &mut other
    {
        *radius = radius.next_up();
    }
    assert_eq!(same_support(&a, &other), None);
}
