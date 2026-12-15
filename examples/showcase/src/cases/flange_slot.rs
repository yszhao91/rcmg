//! 法兰实例的对称长圆槽。尺寸通过原约束求解器确定，实体保留直线和半圆的原生参数。
use crate::model::number;
use rcmg_cad::constraints::{
    Constraint as C, ConstraintAxis, ConstraintSolver, GeometricEntity as E, SolverParams,
};
use rcmg_cad::{ExactProfileEdge, ExactProfileLoop, ExactProfileRegion, extrude_exact_regions};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry};
use serde_json::{Value, json};
use std::f32::consts::FRAC_PI_2;

pub(super) fn tool(input: &Value, height: f32) -> Result<(BRepTopology, Value), String> {
    // 最大半长 0.32 + 0.19 = 0.51 m，距最内侧螺栓孔边缘至少 0.06 m。
    let width = number(input, "slot_width_m", 0.12, 0.38)? as f32;
    let pitch = number(input, "slot_pitch_m", 0.24, 0.64)? as f32;
    let mut solver = ConstraintSolver::new().with_params(SolverParams {
        tolerance: 1e-7,
        ..Default::default()
    });
    let origin = solver.add_entity(E::Point(XYZ::ZERO));
    solver.fix_entity(origin);
    let center = solver.add_entity(E::Point(XYZ::new(0.21, 0., 0.)));
    let top = solver.add_entity(E::Point(XYZ::new(0.21, 0.12, 0.)));
    let bottom = solver.add_entity(E::Point(XYZ::new(0.21, -0.12, 0.)));
    // 右侧直径的中点落在槽的水平轴线上。左侧由同一尺寸镜像构造。
    for constraint in [
        C::LockCoordinate {
            entity: center,
            axis: ConstraintAxis::Z,
            value: 0.,
        },
        C::LockCoordinate {
            entity: top,
            axis: ConstraintAxis::Z,
            value: 0.,
        },
        C::HorizontalPoints {
            point_a: origin,
            point_b: center,
        },
        C::Distance {
            entity_a: origin,
            entity_b: center,
            distance: pitch * 0.5,
        },
        C::MidpointPoints {
            point: center,
            start: bottom,
            end: top,
        },
        C::VerticalPoints {
            point_a: bottom,
            point_b: top,
        },
        C::Distance {
            entity_a: bottom,
            entity_b: top,
            distance: width,
        },
    ] {
        solver
            .add_constraint(constraint)
            .map_err(|e| format!("Slot constraint: {e:?}"))?;
    }
    let report = solver.solve().map_err(|e| format!("Slot solver: {e:?}"))?;
    if !report.converged || report.dof_analysis.remaining_dof != 0 {
        return Err(format!(
            "Slot solve: {:?}, residual {}",
            report.termination, report.residual
        ));
    }
    let point = |id| match solver.get_entity(id) {
        Some(E::Point(p)) => Ok(*p),
        _ => Err("Slot point unavailable"),
    };
    let half = point(center)?.x;
    let radius = (point(top)?.y - point(bottom)?.y) * 0.5;
    if !half.is_finite()
        || !radius.is_finite()
        || (2. * half - pitch).abs() > 1e-6
        || (2. * radius - width).abs() > 1e-6
    {
        return Err("Slot solution outside positive dimension branch".into());
    }
    let receipt = json!({"width_m":radius*2.,"pitch_m":half*2.,"length_m":2.*(half+radius),
        "remaining_dof":report.dof_analysis.remaining_dof,"normalized_residual":report.residual,
        "iterations":report.iterations,"edges":["bottom","right-low","right-high","top","left-high","left-low"]});
    Ok((extrude(half, radius, height)?, receipt))
}

fn extrude(half: f32, radius: f32, height: f32) -> Result<BRepTopology, String> {
    let base = XYZ::Z * -0.12;
    let right = base + XYZ::X * half;
    let left = base - XYZ::X * half;
    let offset = XYZ::Y * radius;
    let segment = |name: &str, start, end| ExactProfileEdge {
        source_name: format!("slot/{name}"),
        start,
        end,
        curve: CurveGeometry::Line { start, end },
        parameter_range: (0., 1.),
    };
    // 在两个半圆的最外点显式分边，圆柱周期接缝与侧壁边界重合，保留精确四分之一弧。
    let arc = |name: &str, center: XYZ<f32>, direction: XYZ<f32>| ExactProfileEdge {
        source_name: format!("slot/{name}"),
        start: center + direction * radius,
        end: center + XYZ::Z.cross(direction) * radius,
        curve: CurveGeometry::CircularArc {
            center,
            normal: XYZ::Z,
            reference_direction: direction,
            radius,
            start_angle: 0.,
            end_angle: FRAC_PI_2,
        },
        parameter_range: (0., FRAC_PI_2),
    };
    let region = ExactProfileRegion {
        source_name: "slot".into(),
        holes: vec![],
        outer: ExactProfileLoop {
            source_name: "slot/rim".into(),
            edges: vec![
                segment("bottom", left - offset, right - offset),
                arc("right-low", right, -XYZ::Y),
                arc("right-high", right, XYZ::X),
                segment("top", right + offset, left + offset),
                arc("left-high", left, XYZ::Y),
                arc("left-low", left, -XYZ::X),
            ],
        },
    };
    Ok(extrude_exact_regions(
        &[region],
        base,
        XYZ::X,
        XYZ::Y,
        XYZ::Z * (height + 0.24),
        1e-6,
    )?
    .topology)
}
