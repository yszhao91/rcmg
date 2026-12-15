//! 利用现有约束求解器计算轴线、两侧对称控制点与标高。输入和返回长度均为 m。
use crate::constraints::{
    Constraint as C, ConstraintAxis as Axis, ConstraintSolver, GeometricEntity as E,
};
use rcmg_core::XYZ;
use serde_json::{Value, json};

pub(super) struct Section {
    pub half: f32,
    pub height: f32,
    pub report: Value,
}

pub(super) fn section(width: f32, height: f32, arch: bool) -> Result<Section, String> {
    let mut solver = ConstraintSolver::new();
    let origin = solver.add_entity(E::Point(XYZ::ZERO));
    solver.fix_entity(origin);
    let center = solver.add_entity(E::Point(XYZ::new(0., height - 0.12, 0.)));
    let left = solver.add_entity(E::Point(XYZ::new(-0.47 * width, height, 0.)));
    let right = solver.add_entity(E::Point(XYZ::new(0.52 * width, height, 0.)));
    // 圆拱的右墙底由半净宽定位。与支撑圆相切时，切点须同时位于起拱标高。
    let mut relations = vec![
        C::VerticalPoints {
            point_a: origin,
            point_b: center,
        },
        C::LockCoordinate {
            entity: center,
            axis: Axis::Z,
            value: 0.,
        },
        C::DistanceY {
            entity_a: origin,
            entity_b: center,
            distance: height,
        },
        C::MidpointPoints {
            point: center,
            start: left,
            end: right,
        },
        C::HorizontalPoints {
            point_a: left,
            point_b: right,
        },
        C::LockCoordinate {
            entity: right,
            axis: Axis::Z,
            value: 0.,
        },
        C::DistanceX {
            entity_a: left,
            entity_b: right,
            distance: width,
        },
    ];
    let mut apex = None;
    if arch {
        let foot = solver.add_entity(E::Point(XYZ::new(width * 0.49, 0., 0.)));
        // 固定墙底所在水平面，同时用外部独立的拱顶半径控制圆。切向残差以
        // 圆心对墙线的有向距离表示，另用垂直关系排除偏斜的另一支解。
        relations.extend([
            C::LockCoordinate {
                entity: foot,
                axis: Axis::Z,
                value: 0.,
            },
            C::HorizontalPoints {
                point_a: foot,
                point_b: origin,
            },
            C::VerticalPoints {
                point_a: foot,
                point_b: right,
            },
        ]);
        let crown = solver.add_entity(E::Point(XYZ::new(0., height + width * 0.46, 0.)));
        apex = Some(crown);
        relations.extend([
            C::LockCoordinate {
                entity: crown,
                axis: Axis::Z,
                value: 0.,
            },
            C::VerticalPoints {
                point_a: center,
                point_b: crown,
            },
            C::TangentLineCirclePoints {
                line_start: foot,
                line_end: right,
                center,
                rim: crown,
                plane_normal: XYZ::Z,
                side: 1.,
            },
        ]);
    }
    let kinds = relations.iter().map(C::kind_name).collect::<Vec<_>>();
    for c in relations {
        solver
            .add_constraint(c)
            .map_err(|e| format!("Section constraint: {e:?}"))?;
    }
    let result = solver
        .solve()
        .map_err(|e| format!("Section solve: {e:?}"))?;
    let Some(E::Point(r)) = solver.get_entity(right) else {
        return Err("Missing section point".into());
    };
    let Some(E::Point(l)) = solver.get_entity(left) else {
        return Err("Missing section point".into());
    };
    let half = (r.x - l.x) * 0.5;
    let h = (l.y + r.y) * 0.5;
    if !result.converged
        || result.dof_analysis.remaining_dof != 0
        || (half * 2. - width).abs() > 1e-4
        || (h - height).abs() > 1e-4
    {
        return Err(format!(
            "Section {} DOF, residual {}",
            result.dof_analysis.remaining_dof, result.residual
        ));
    }
    let half = if let Some(id) = apex {
        let Some(E::Point(crown)) = solver.get_entity(id) else {
            return Err("Missing crown".into());
        };
        let radius = crown.y - h;
        if (radius - half).abs() > 1e-4 {
            return Err("Arch does not meet both walls".into());
        }
        radius
    } else {
        half
    };
    Ok(Section {
        half,
        height: h,
        report: json!({"constraints":kinds,"remaining_dof":result.dof_analysis.remaining_dof,"iterations":result.iterations,"residual":result.residual}),
    })
}
