//! 只对原求解器实体采样显示；约束满足性不由画图函数判断。
use crate::model::{Label, Scene, line, xyz};
use rcmg_cad::constraints::GeometricEntity as E;
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve as Curve;

pub fn scene(entities: &[E], color: &'static str) -> Scene {
    let mut lines = vec![];
    let mut labels = vec![];
    for (id, e) in entities.iter().enumerate() {
        let points = match e {
            E::Point(p) => {
                let p = xyz(*p);
                // 点标记不能凭空引入Z范围，把真实XY约束图误判成三维。
                for axis in 0..2 {
                    let mut a = p;
                    let mut b = p;
                    a[axis] -= 0.025;
                    b[axis] += 0.025;
                    lines.push(line(vec![a, b], color));
                }
                vec![p]
            }
            E::Line { start, end } => vec![xyz(*start), xyz(*end)],
            E::Circle {
                center,
                radius,
                normal,
            } => {
                let c = Curve::Circle {
                    center: *center,
                    rim: *center + XYZ::new(*radius, 0., 0.),
                    normal: *normal,
                };
                sample(&c)
            }
            E::Arc {
                center,
                radius,
                start_angle,
                end_angle,
                normal,
            } => {
                // 示例圆弧输入在XY；仍通过原参数曲线求值，不在前端另造圆弧。
                let p = |a: f32| *center + XYZ::new(radius * a.cos(), radius * a.sin(), 0.);
                sample(&Curve::CircularArc {
                    center: *center,
                    start: p(*start_angle),
                    end: p(*end_angle),
                    normal: *normal,
                    clockwise: end_angle < start_angle,
                })
            }
            E::Curve(c) => sample(c),
            E::Parameter(_) => vec![],
        };
        if let Some(p) = points.first() {
            labels.push(Label {
                point: *p,
                text: id.to_string(),
            });
        }
        if points.len() > 1 {
            lines.push(line(points, color));
        }
    }
    Scene {
        dimension: 3,
        lines,
        triangles: vec![],
        labels,
    }
}
pub(super) fn sample(curve: &Curve) -> Vec<[f64; 3]> {
    let (lo, hi) = curve.domain();
    (0..=64)
        .map(|i| xyz(curve.point_at(lo + (hi - lo) * i as f32 / 64.)))
        .collect()
}

/// 为点式约束显示其作者定义的线、圆与弧；不在显示阶段计算满足性。
pub fn constraints(
    scene: &mut Scene,
    entities: &[E],
    constraints: &[rcmg_cad::constraints::Constraint],
    color: &'static str,
) {
    use rcmg_cad::constraints::{AngleBranch, Constraint as C, EntityId};
    let p = |id: EntityId| match entities[id.0] {
        E::Point(p) => p,
        _ => unreachable!("原求解器已验证点引用"),
    };
    let mut segment = |a, b| scene.lines.push(line(vec![xyz(p(a)), xyz(p(b))], color));
    for c in constraints {
        match *c {
            C::Distance {
                entity_a: a,
                entity_b: b,
                ..
            }
            | C::DistanceX {
                entity_a: a,
                entity_b: b,
                ..
            }
            | C::DistanceY {
                entity_a: a,
                entity_b: b,
                ..
            }
            | C::DistanceZ {
                entity_a: a,
                entity_b: b,
                ..
            }
            | C::Coincident {
                point_a: a,
                point_b: b,
            }
            | C::HorizontalPoints {
                point_a: a,
                point_b: b,
            }
            | C::VerticalPoints {
                point_a: a,
                point_b: b,
            } => segment(a, b),
            C::PointLineDistancePoints { start, end, .. }
            | C::PointOnLinePoints { start, end, .. }
            | C::PointOnRayPoints {
                origin: start,
                through: end,
                ..
            }
            | C::MidpointPoints { start, end, .. } => segment(start, end),
            C::Collinear {
                point_a: a,
                point_b: b,
                point_c: c,
            } => {
                segment(a, b);
                segment(b, c);
            }
            C::EqualAnglePoints {
                a0,
                apex_a,
                a1,
                b0,
                apex_b,
                b1,
                ..
            } => {
                segment(apex_a, a0);
                segment(apex_a, a1);
                segment(apex_b, b0);
                segment(apex_b, b1);
            }
            C::AnglePoints { a0, a1, b0, b1, .. }
            | C::ParallelPoints { a0, a1, b0, b1 }
            | C::PerpendicularPoints { a0, a1, b0, b1 }
            | C::ParallelDistancePoints { a0, a1, b0, b1, .. } => {
                segment(a0, a1);
                segment(b0, b1);
            }
            C::DistanceRelationPoints {
                entity_a: a,
                entity_b: b,
                entity_c: c,
                entity_d: d,
                ..
            }
            | C::EqualDistance {
                entity_a: a,
                entity_b: b,
                entity_c: c,
                entity_d: d,
            } => {
                segment(a, b);
                segment(c, d);
            }
            C::SymmetricPoints {
                a,
                b,
                axis_start,
                axis_end,
            }
            | C::PlanarSymmetricPoints {
                a,
                b,
                axis_start,
                axis_end,
                ..
            } => {
                segment(axis_start, axis_end);
                segment(a, b);
            }
            _ => {}
        }
    }
    for c in constraints {
        let circle = |center, rim| Curve::Circle {
            center: p(center),
            rim: p(rim),
            normal: XYZ::new(0., 0., 1.),
        };
        let curves = match *c {
            C::PointOnCirclePoints { center, rim, point } => {
                // 三点弧的等半径条件只显示两条半径，不能把支承圆误画成可附着域。
                if constraints.iter().any(|other| matches!(*other,
                    C::ArcSagittaPoints {center:c,start,end,..} | C::ArcLengthPoints {center:c,start,end,..} | C::ArcSweepAnglePoints {center:c,start,end,..}
                    if (c,start,end)==(center,rim,point))) {
                    scene.lines.push(line(vec![xyz(p(rim)),xyz(p(center)),xyz(p(point))],color));
                    vec![]
                }else{vec![circle(center,rim)]}
            }
            C::TangentLineCirclePoints {
                line_start,
                line_end,
                center,
                rim,
                ..
            } => {
                scene
                    .lines
                    .push(line(vec![xyz(p(line_start)), xyz(p(line_end))], color));
                vec![circle(center, rim)]
            }
            C::TangentCirclesPoints {
                center_a,
                rim_a,
                center_b,
                rim_b,
                ..
            } => vec![circle(center_a, rim_a), circle(center_b, rim_b)],
            C::ArcLengthPoints {
                center,
                start,
                end,
                branch,
                ..
            }
            | C::ArcSagittaPoints {
                center,
                start,
                end,
                branch,
                ..
            }
            | C::ArcSweepAnglePoints {
                center,
                start,
                end,
                branch,
                ..
            } => vec![Curve::CircularArc {
                center: p(center),
                start: p(start),
                end: p(end),
                normal: XYZ::new(0., 0., 1.),
                clockwise: match branch {
                    AngleBranch::Clockwise => true,
                    AngleBranch::CounterClockwise => false,
                    AngleBranch::Minor | AngleBranch::Reflex => {
                        let cross = (p(start) - p(center)).cross(p(end) - p(center));
                        (cross.z < 0.) != (branch == AngleBranch::Reflex)
                    }
                },
            }],
            _ => vec![],
        };
        for curve in curves {
            if let C::ArcSagittaPoints { start, end, .. } = *c {
                let midpoint = (p(start) + p(end)) * 0.5;
                scene
                    .lines
                    .push(line(vec![xyz(p(start)), xyz(p(end))], color));
                scene
                    .lines
                    .push(line(vec![xyz(midpoint), xyz(curve.point_at(0.5))], color));
            }
            scene.lines.push(line(sample(&curve), color));
        }
        super::draw_curve_probe::append(scene, entities, c, color);
    }
}
