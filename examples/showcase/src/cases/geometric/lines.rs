use super::fixture::Fixture;
use rcmg_cad::constraints::{AngleBranch, Constraint as C};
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
        "Angle" | "Parallel" | "Perpendicular" | "EqualLength" => {
            let a = f.line([0., 0.], [2. * s, 0.], true);
            let end = match kind {
                "Angle" => [2. * s * theta.cos() + j, 2. * s * theta.sin() - j],
                "Perpendicular" => [j, 2. * s],
                _ => [2. * s + j, j],
            };
            let b = f.line([0., 0.], end, false);
            match kind {
                "Angle" => C::Angle {
                    line_a: a,
                    line_b: b,
                    angle,
                    branch,
                    plane_normal: normal,
                },
                "Parallel" => C::Parallel {
                    line_a: a,
                    line_b: b,
                },
                "Perpendicular" => C::Perpendicular {
                    line_a: a,
                    line_b: b,
                },
                _ => C::EqualLength {
                    line_a: a,
                    line_b: b,
                },
            }
        }
        "Horizontal" | "Vertical" => {
            let end = if kind == "Horizontal" {
                [2. * s, j]
            } else {
                [j, 2. * s]
            };
            let l = f.line([0., 0.], end, false);
            if kind == "Horizontal" {
                C::Horizontal { line: l }
            } else {
                C::Vertical { line: l }
            }
        }
        "Symmetric" => {
            let a = f.point(-s, s, 0., true);
            let b = f.point(s + j, s - j, 0., false);
            let axis = f.line([0., 0.], [0., 2. * s], true);
            C::Symmetric {
                entity_a: a,
                entity_b: b,
                axis,
            }
        }
        "PointOnLine" | "Midpoint" => {
            let line = f.line([-s, 0.], [s, 0.], true);
            let p = f.point(j, s + j, 0., false);
            if kind == "Midpoint" {
                C::Midpoint { point: p, line }
            } else {
                C::PointOnLine { point: p, line }
            }
        }
        "AnglePoints" | "ParallelPoints" | "PerpendicularPoints" => {
            let a0 = f.point(0., 0., 0., true);
            let a1 = f.point(2. * s, 0., 0., true);
            let b0 = f.point(0., 0., 0., true);
            let end = if kind == "AnglePoints" {
                [2. * s * theta.cos() + j, 2. * s * theta.sin() - j]
            } else if kind == "PerpendicularPoints" {
                [j, 2. * s]
            } else {
                [2. * s, j]
            };
            let b1 = f.point(end[0], end[1], 0., false);
            f.plane_lock(b1);
            match kind {
                "AnglePoints" => C::AnglePoints {
                    a0,
                    a1,
                    b0,
                    b1,
                    angle,
                    branch,
                    plane_normal: normal,
                },
                "ParallelPoints" => C::ParallelPoints { a0, a1, b0, b1 },
                _ => C::PerpendicularPoints { a0, a1, b0, b1 },
            }
        }
        _ => return None,
    };
    f.primary(c);
    Some(f)
}
