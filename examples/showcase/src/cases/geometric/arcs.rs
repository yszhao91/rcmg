use super::fixture::Fixture;
use rcmg_cad::constraints::{AngleBranch, Constraint as C, GeometricEntity};
use rcmg_core::XYZ;

pub fn build(kind: &str, s: f32, j: f32, angle: f32, branch: AngleBranch) -> Option<Fixture> {
    let mut f = Fixture::new();
    let normal = XYZ::new(0., 0., 1.);
    let theta = match branch {
        AngleBranch::Reflex => core::f32::consts::TAU - angle,
        AngleBranch::Clockwise => -angle,
        _ => angle,
    };
    let c = match kind {
        "ArcLength" => {
            let arc = f.entity(
                GeometricEntity::Arc {
                    center: XYZ::new(0., 0., 0.),
                    radius: s + j,
                    start_angle: 0.,
                    end_angle: if matches!(branch, AngleBranch::Clockwise) {
                        -angle
                    } else {
                        angle
                    },
                    normal,
                },
                false,
            );
            C::ArcLength {
                arc,
                length: s * angle,
            }
        }
        "ArcLengthPoints" | "ArcSweepAnglePoints" => {
            let center = f.point(0., 0., 0., true);
            let start = f.point(s, 0., 0., true);
            let end = f.point(s * theta.cos() + j, s * theta.sin() + j, 0., false);
            f.plane_lock(end);
            // 三点弧的半径一致性独立于弧长/扫角，必须显式提供，不能靠显示器补圆。
            f.constraints.push(C::PointOnCirclePoints {
                point: end,
                center,
                rim: start,
            });
            if kind == "ArcLengthPoints" {
                C::ArcLengthPoints {
                    center,
                    start,
                    end,
                    length: s * angle,
                    branch,
                    plane_normal: normal,
                }
            } else {
                C::ArcSweepAnglePoints {
                    center,
                    start,
                    end,
                    angle,
                    branch,
                    plane_normal: normal,
                }
            }
        }
        _ => return None,
    };
    f.primary(c);
    Some(f)
}

/// 固定首弧，扰动第二条曲线起点。接头由原约束求解器同时满足位置和切向。
pub(super) fn join(
    s: f32,
    j: f32,
    second_arc: bool,
    alignment: rcmg_cad::constraints::TangentAlignment,
) -> Fixture {
    use super::curves::parameter;
    use rcmg_curve::{CurveControl, ParametricCurve as Curve};
    let mut f = Fixture::new();
    let normal = XYZ::new(0., 0., 1.);
    let a = f.curve(
        Curve::CircularArc {
            center: XYZ::new(0., -s, 0.),
            start: XYZ::new(-s, -s, 0.),
            end: XYZ::ZERO,
            normal,
            clockwise: true,
        },
        true,
    );
    let opposite = alignment == rcmg_cad::constraints::TangentAlignment::Opposite;
    let dir = if opposite { -1. } else { 1. };
    let b = if second_arc {
        let (sin, cos) = (j / s).sin_cos();
        let center = XYZ::new(0., s, 0.);
        let end = XYZ::new(dir * s, s, 0.);
        let arc = f.curve(
            Curve::CircularArc {
                center,
                start: XYZ::new(dir * s * sin, s * (1. - cos), 0.),
                end,
                normal,
                clockwise: opposite,
            },
            false,
        );
        for (control, p) in [(CurveControl::Center, center), (CurveControl::End, end)] {
            let point = f.entity(GeometricEntity::Point(p), true);
            f.constraints.push(C::CurveControlPoint {
                curve: arc,
                control,
                point,
            });
        }
        arc
    } else {
        f.curve(
            Curve::Line {
                start: XYZ::new(j, j, 0.),
                end: XYZ::new(dir * s, 0., 0.),
            },
            false,
        )
    };
    let pa = parameter(&mut f, 1.);
    let pb = parameter(&mut f, 0.);
    f.primary(C::CurveTangent {
        curve_a: a,
        parameter_a: pa,
        curve_b: b,
        parameter_b: pb,
        alignment,
        coincident: true,
    });
    f
}
