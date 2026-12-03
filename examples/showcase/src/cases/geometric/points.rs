use super::fixture::Fixture;
use rcmg_cad::constraints::{Constraint as C, ConstraintAxis, DistanceSide};
use rcmg_core::XYZ;

pub fn build(kind: &str, s: f32, j: f32, side: DistanceSide) -> Option<Fixture> {
    let mut f = Fixture::new();
    let normal = XYZ::new(0., 0., 1.);
    let c = match kind {
        "Distance" | "DistanceX" | "DistanceY" | "DistanceZ" => {
            let a = f.point(0., 0., 0., true);
            let b = f.point(2. * s + j, j, j, false);
            match kind {
                "Distance" => C::Distance {
                    entity_a: a,
                    entity_b: b,
                    distance: 2. * s,
                },
                "DistanceX" => C::DistanceX {
                    entity_a: a,
                    entity_b: b,
                    distance: 2. * s,
                },
                "DistanceY" => C::DistanceY {
                    entity_a: a,
                    entity_b: b,
                    distance: 2. * s,
                },
                _ => C::DistanceZ {
                    entity_a: a,
                    entity_b: b,
                    distance: 2. * s,
                },
            }
        }
        "Coincident" | "HorizontalPoints" | "VerticalPoints" => {
            let a = f.point(0., 0., 0., true);
            let b = f.point(s + j, j, 0., false);
            match kind {
                "Coincident" => C::Coincident {
                    point_a: a,
                    point_b: b,
                },
                "HorizontalPoints" => C::HorizontalPoints {
                    point_a: a,
                    point_b: b,
                },
                _ => C::VerticalPoints {
                    point_a: a,
                    point_b: b,
                },
            }
        }
        "Collinear" => {
            let a = f.point(0., 0., 0., true);
            let b = f.point(2. * s, 0., 0., true);
            let c = f.point(s, j, 0., false);
            C::Collinear {
                point_a: a,
                point_b: b,
                point_c: c,
            }
        }
        "LockCoordinate" | "Fixed" => {
            let p = f.point(s + j, j, 0., false);
            if kind == "Fixed" {
                C::Fixed { entity: p }
            } else {
                C::LockCoordinate {
                    entity: p,
                    axis: ConstraintAxis::X,
                    value: 2. * s,
                }
            }
        }
        "EqualDistance" => {
            let a = f.point(0., 0., 0., true);
            let b = f.point(2. * s, 0., 0., true);
            let c = f.point(0., 3. * s, 0., true);
            let d = f.point(1.7 * s, 3. * s + j, 0., false);
            C::EqualDistance {
                entity_a: a,
                entity_b: b,
                entity_c: c,
                entity_d: d,
            }
        }
        "PointLineDistancePoints" | "PointOnLinePoints" | "PointOnRayPoints" | "MidpointPoints" => {
            let a = f.point(0., 0., 0., true);
            let b = f.point(2. * s, 0., 0., true);
            let sign = if side == DistanceSide::Right { -1. } else { 1. };
            let p = f.point(s, (s + j) * sign, 0., false);
            f.plane_lock(p);
            match kind {
                "PointLineDistancePoints" => C::PointLineDistancePoints {
                    point: p,
                    start: a,
                    end: b,
                    distance: s,
                    side,
                    plane_normal: normal,
                },
                "PointOnLinePoints" => C::PointOnLinePoints {
                    point: p,
                    start: a,
                    end: b,
                },
                "PointOnRayPoints" => C::PointOnRayPoints {
                    point: p,
                    origin: a,
                    through: b,
                },
                _ => C::MidpointPoints {
                    point: p,
                    start: a,
                    end: b,
                },
            }
        }
        "ParallelDistancePoints" => {
            let a0 = f.point(0., 0., 0., true);
            let a1 = f.point(3. * s, 0., 0., true);
            let sign = if side == DistanceSide::Right { -1. } else { 1. };
            let b0 = f.point(0., s * sign + j, 0., false);
            let b1 = f.point(3. * s, s * sign - j, 0., false);
            f.plane_lock(b0);
            f.plane_lock(b1);
            C::ParallelDistancePoints {
                a0,
                a1,
                b0,
                b1,
                distance: s,
                side,
                plane_normal: normal,
            }
        }
        "SymmetricPoints" | "PlanarSymmetricPoints" => {
            let a = f.point(-s, s, 0., true);
            let b = f.point(s + j, s - j, 0., false);
            let start = f.point(0., 0., 0., true);
            let end = f.point(0., 2. * s, 0., true);
            f.plane_lock(b);
            if kind == "SymmetricPoints" {
                C::SymmetricPoints {
                    a,
                    b,
                    axis_start: start,
                    axis_end: end,
                }
            } else {
                C::PlanarSymmetricPoints {
                    a,
                    b,
                    axis_start: start,
                    axis_end: end,
                    plane_normal: normal,
                }
            }
        }
        "PointOnCirclePoints" => {
            let center = f.point(0., 0., 0., true);
            let rim = f.point(s, 0., 0., true);
            let p = f.point(s + j, j, 0., false);
            f.plane_lock(p);
            C::PointOnCirclePoints {
                point: p,
                center,
                rim,
            }
        }
        _ => return None,
    };
    f.primary(c);
    Some(f)
}
