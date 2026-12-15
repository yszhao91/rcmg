//! 纵向桥身。侧面在 ZY 平面按 -X 方向拉伸，正立面在 XY 平面按 Z 方向拉伸。
use super::{
    BridgeType,
    assembly::{Assembly, segment},
};
use crate::{
    ExactProfileEdge,
    constraints::{
        AngleBranch, Constraint as C, ConstraintAxis as Axis, ConstraintSolver,
        GeometricEntity as E,
    },
};
use rcmg_core::XYZ;
use rcmg_topo::CurveGeometry;
use serde_json::{Value, json};

pub(super) fn box_girder(
    a: &mut Assembly,
    i: usize,
    z: [f32; 2],
    x: f32,
    y: f32,
    d: f32,
) -> Result<(), String> {
    let b = x + 0.46;
    let p = y + d;
    // 两个反向内环，整跨保持贯通的空腔及中腹板。
    let mut holes = vec![];
    for s in [-1., 1.] {
        let mut h = vec![
            [s * 0.1, y + 0.14],
            [s * 0.1, p - 0.14],
            [s * (b + 0.16), p - 0.14],
            [s * (b - 0.16), y + 0.14],
        ];
        if s < 0. {
            h.reverse()
        }
        holes.push(h);
    }
    a.profile(
        &format!("span-{i}/two-cell"),
        &[
            [-b, y],
            [b, y],
            [b + 0.4, p - 0.12],
            [b + 0.78, p - 0.12],
            [b + 0.78, p],
            [-b - 0.78, p],
            [-b - 0.78, p - 0.12],
            [-b - 0.4, p - 0.12],
        ],
        &holes,
        z,
        false,
    )
}

/// 约束端点、对称轴与弓高。圆心只能沿跨中竖轴移动，取小于半圆的正拱分支。
fn solve_arch(half: f32, rise: f32) -> Result<(f32, Value), String> {
    let mut solver = ConstraintSolver::new();
    let start = solver.add_entity(E::Point(XYZ::new(half, 0., 0.)));
    let end = solver.add_entity(E::Point(XYZ::new(-half, 0., 0.)));
    solver.fix_entity(start);
    solver.fix_entity(end);
    let center = solver.add_entity(E::Point(XYZ::new(0., -half * 0.72, 0.)));
    for c in [
        C::LockCoordinate {
            entity: center,
            axis: Axis::X,
            value: 0.,
        },
        C::LockCoordinate {
            entity: center,
            axis: Axis::Z,
            value: 0.,
        },
        C::ArcSagittaPoints {
            center,
            start,
            end,
            sagitta_m: rise,
            branch: AngleBranch::Minor,
            plane_normal: XYZ::Z,
        },
    ] {
        solver
            .add_constraint(c)
            .map_err(|e| format!("Arch relation {e:?}"))?;
    }
    let result = solver.solve().map_err(|e| format!("Arch solve {e:?}"))?;
    let Some(E::Point(c)) = solver.get_entity(center) else {
        return Err("Missing arch center".into());
    };
    let drop = -c.y;
    let r = half.hypot(drop);
    if !result.converged
        || result.dof_analysis.remaining_dof != 0
        || drop <= 0.
        || (r - drop - rise).abs() > 1e-4
    {
        return Err(format!(
            "Arch outside requested branch, residual {}",
            result.residual
        ));
    }
    Ok((
        drop,
        json!({"radius_m":r,"rise_m":r-drop,"chord_m":half*2.,"remaining_dof":result.dof_analysis.remaining_dof,"iterations":result.iterations,"residual":result.residual}),
    ))
}

fn curve(
    name: &str,
    c: XYZ<f32>,
    a: XYZ<f32>,
    b: XYZ<f32>,
    n: XYZ<f32>,
    angle: f32,
) -> ExactProfileEdge {
    let delta = a - c;
    let radius = delta.length();
    ExactProfileEdge {
        source_name: name.into(),
        start: a,
        end: b,
        curve: CurveGeometry::CircularArc {
            center: c,
            normal: n,
            reference_direction: delta / radius,
            radius,
            start_angle: 0.,
            end_angle: angle,
        },
        parameter_range: (0., angle),
    }
}

struct Bay {
    mid: f32,
    half: f32,
    base: f32,
    range: [f32; 2],
}
impl Bay {
    fn rib(&self, a: &mut Assembly, id: &str, drop: f32) -> Result<(), String> {
        let Self {
            mid,
            half,
            base,
            range,
        } = *self;
        let pt = |z: f32, y: f32| XYZ::new(-range[0], base + y, mid + z);
        let c = pt(0., -drop);
        let dy = XYZ::Y * 0.32;
        let (l, r) = (pt(-half, 0.), pt(half, 0.));
        let sweep = 2. * half.atan2(drop);
        a.solid(
            id,
            vec![
                curve("intrados", c, l, r, XYZ::X, sweep),
                segment("right", r, r + dy),
                curve("extrados", c + dy, r + dy, l + dy, -XYZ::X, sweep),
                segment("left", l + dy, l),
            ],
            vec![],
            range,
            true,
        )?;
        for j in -2..=2 {
            let z = half * j as f32 / 3.;
            let (p, q) = (z - 0.055, z + 0.055);
            let crown = |u: f32| (half * half + drop * drop - u * u).sqrt() - drop;
            let (bottom, foot) = (pt(p, 0.), pt(q, 0.));
            let (left, right) = (pt(p, crown(p)), pt(q, crown(q)));
            let angle = q.atan2(crown(q) + drop) - p.atan2(crown(p) + drop);
            a.solid(
                &format!("{id}/hanger-{j}"),
                vec![
                    segment("base", bottom, foot),
                    segment("east", foot, right),
                    curve("contact", c, right, left, -XYZ::X, angle),
                    segment("west", left, bottom),
                ],
                vec![],
                range,
                true,
            )?;
        }
        Ok(())
    }
    fn truss(&self, a: &mut Assembly, id: &str, rise: f32) -> Result<(), String> {
        let Self {
            mid,
            half,
            base,
            range,
        } = *self;
        let (l, r, p) = (mid - half, mid + half, base + rise);
        let mut holes = vec![];
        let step = half / 3.;
        for i in 0..6 {
            let z = l + i as f32 * step;
            let (x, w, y, t) = (z + 0.10, z + step - 0.10, base + 0.18, p - 0.18);
            let (u, v) = (x + 0.18, w - 0.18);
            if i % 2 == 0 {
                holes.push(vec![[x, y + 0.24], [x, t], [v, t]]);
                holes.push(vec![[u, y], [w, t - 0.24], [w, y]]);
            } else {
                holes.push(vec![[x, y], [x, t - 0.24], [v, y]]);
                holes.push(vec![[u, t], [w, t], [w, y + 0.24]]);
            }
        }
        a.profile(
            id,
            &[[l, base], [r, base], [r, p], [l, p]],
            &holes,
            range,
            true,
        )
    }
}
pub(super) fn superstructure(
    a: &mut Assembly,
    kind: BridgeType,
    stations: &[f32],
    x: f32,
    y: f32,
    ratio: f32,
) -> Result<Option<Value>, String> {
    let span = stations[1] - stations[0];
    let half = span * 0.5;
    let rise = span * ratio;
    let arch = if kind == BridgeType::ThroughArch {
        Some(solve_arch(half, rise)?)
    } else {
        None
    };
    for (i, z) in stations.windows(2).enumerate() {
        for s in [-1., 1.] {
            let bay = Bay {
                mid: (z[0] + z[1]) * 0.5,
                half,
                base: y,
                range: [s * x - 0.14, s * x + 0.14],
            };
            let id = format!("span-{i}/side-{s}");
            if let Some((drop, _)) = arch.as_ref() {
                bay.rib(a, &id, *drop)?
            } else {
                bay.truss(a, &id, rise)?
            }
        }
    }
    Ok(arch.map(|(_, v)| v))
}
