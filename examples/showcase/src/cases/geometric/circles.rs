use super::fixture::Fixture;
use rcmg_cad::constraints::{Constraint as C, TangentMode};
use rcmg_core::XYZ;

pub fn build(kind: &str, s: f32, j: f32, mode: TangentMode) -> Option<Fixture> {
    let mut f = Fixture::new();
    let c = match kind {
        "Radius" | "Diameter" => {
            let circle = f.circle([0., 0.], s + j, false);
            if kind == "Radius" {
                C::Radius { circle, radius: s }
            } else {
                C::Diameter {
                    circle,
                    diameter: 2. * s,
                }
            }
        }
        "EqualRadius" | "Concentric" | "CircleTangent" => {
            let ra = if mode == TangentMode::Internal {
                2. * s
            } else {
                s
            };
            let a = f.circle([0., 0.], ra, true);
            let center = if kind == "Concentric" {
                [j, j]
            } else if mode == TangentMode::Internal {
                [s, 0.]
            } else {
                [2. * s, 0.]
            };
            let b = f.circle(center, s + j, false);
            match kind {
                "EqualRadius" => C::EqualRadius {
                    circle_a: a,
                    circle_b: b,
                },
                "Concentric" => C::Concentric {
                    circle_a: a,
                    circle_b: b,
                },
                _ => C::CircleTangent {
                    circle_a: a,
                    circle_b: b,
                    mode,
                },
            }
        }
        "Tangent" => {
            let circle = f.circle([0., 0.], s, true);
            let line = f.line([-2. * s, s + j], [2. * s, s - j], false);
            C::Tangent {
                curve_a: line,
                curve_b: circle,
                point: None,
            }
        }
        "PointOnCircle" => {
            let circle = f.circle([0., 0.], s, true);
            let point = f.point(s + j, j, 0., false);
            C::PointOnCircle { point, circle }
        }
        "TangentLineCirclePoints" => {
            let a = f.point(-2. * s, 0., 0., true);
            let b = f.point(2. * s, 0., 0., true);
            let center = f.point(0., s, 0., true);
            let rim = f.point(0., 2. * s + j, 0., false);
            f.plane_lock(rim);
            C::TangentLineCirclePoints {
                line_start: a,
                line_end: b,
                center,
                rim,
                plane_normal: XYZ::new(0., 0., 1.),
                side: 1.,
            }
        }
        "TangentCirclesPoints" => {
            let ca = f.point(0., 0., 0., true);
            let ra = f.point(s, 0., 0., true);
            let cb = f.point(
                if mode == TangentMode::Internal {
                    s * 0.5
                } else {
                    2. * s
                },
                0.,
                0.,
                true,
            );
            let rb = f.point(
                if mode == TangentMode::Internal {
                    s + j
                } else {
                    3. * s + j
                },
                0.,
                0.,
                false,
            );
            f.plane_lock(rb);
            C::TangentCirclesPoints {
                center_a: ca,
                rim_a: ra,
                center_b: cb,
                rim_b: rb,
                mode,
            }
        }
        _ => return None,
    };
    f.primary(c);
    Some(f)
}
