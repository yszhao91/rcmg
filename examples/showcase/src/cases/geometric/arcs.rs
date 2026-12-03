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
                    end_angle: angle,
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
