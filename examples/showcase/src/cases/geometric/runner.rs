//! 原求解器的输入、诊断和前后快照适配。
use super::{arcs, circles, curves, draw, lines, points};
use crate::model::{Frame, Output, count, number};
use rcmg_cad::constraints::solver::{ConstraintSolveWorkspace, TransientSolveGoal};
use rcmg_cad::constraints::{
    AngleBranch, ConstraintSolver, ContinuityOrder, DistanceSide, EntityId, SolverMethod,
    SolverParams, TangentAlignment, TangentMode,
};
use rcmg_core::XYZ;
use serde_json::{Value, json};

pub fn run(kind: &str, v: &Value) -> Result<Output, String> {
    let s = number(v, "scale", 0.25, 4.)? as f32;
    let j = number(v, "perturbation", 0.01, 0.35)? as f32 * s;
    let angle = number(v, "angle", 0.15, 6.1)? as f32;
    let branch = match v["branch"].as_str().unwrap_or("minor") {
        "minor" => AngleBranch::Minor,
        "reflex" => AngleBranch::Reflex,
        "ccw" => AngleBranch::CounterClockwise,
        "cw" => AngleBranch::Clockwise,
        _ => return Err("Unknown angle branch".into()),
    };
    if matches!(
        kind,
        "ArcLength" | "ArcLengthPoints" | "ArcSweepAnglePoints"
    ) && ((branch == AngleBranch::Minor && angle > core::f32::consts::PI)
        || (branch == AngleBranch::Reflex && angle < core::f32::consts::PI))
    {
        return Err(
            "圆弧分支与扫角不符 / Minor requires angle ≤ π, reflex requires angle ≥ π".into(),
        );
    }
    let side = match v["side"].as_str().unwrap_or("left") {
        "left" => DistanceSide::Left,
        "right" => DistanceSide::Right,
        "unsigned" => DistanceSide::Unsigned,
        _ => return Err("Unknown distance side".into()),
    };
    let mode = match v["mode"].as_str().unwrap_or("external") {
        "internal" => TangentMode::Internal,
        "external" => TangentMode::External,
        _ => return Err("Unknown tangent mode".into()),
    };
    let order = match v["continuity"].as_str().unwrap_or("G1") {
        "G0" => ContinuityOrder::G0,
        "G1" => ContinuityOrder::G1,
        "G2" => ContinuityOrder::G2,
        _ => return Err("Unknown continuity order".into()),
    };
    let alignment = match v["alignment"].as_str().unwrap_or("same") {
        "same" => TangentAlignment::Same,
        "opposite" => TangentAlignment::Opposite,
        "any" => TangentAlignment::Any,
        _ => return Err("Unknown tangent alignment".into()),
    };
    let f = if kind == "CurveContinuity"
        && (v.get("curve_a").is_some() || v.get("curve_b").is_some())
    {
        Some(super::curve_pair::build(v, s, j, order, alignment)?)
    } else if kind == "CurveLength" {
        Some(super::length_fixture::build(v, s, j)?)
    } else {
        points::build(kind, s, j, side)
            .or_else(|| lines::build(kind, s, j, angle, branch))
            .or_else(|| circles::build(kind, s, j, mode))
            .or_else(|| arcs::build(kind, s, j, angle, branch))
    };
    let f = match f {
        Some(f) => f,
        None => curves::build(
            kind,
            s,
            j,
            super::curve_options::parse(v, kind)?,
            order,
            alignment,
        )?
        .ok_or("Missing geometric constraint fixture")?,
    };
    if f.constraints[0].kind_name() != kind {
        return Err("Fixture and original constraint kind differ".into());
    }
    solve_fixture(kind, f, v)
}

pub(super) fn solve_fixture(
    kind: &str,
    f: super::fixture::Fixture,
    v: &Value,
) -> Result<Output, String> {
    let iterations = count(v, "iterations", 1, 400)?;
    let method = match v["method"].as_str().unwrap_or("auto") {
        "auto" => SolverMethod::Auto,
        "lm" => SolverMethod::LevenbergMarquardt,
        "dogleg" => SolverMethod::DogLeg,
        "gauss-newton" => SolverMethod::GaussNewton,
        "newton" => SolverMethod::Newton,
        "gradient" => SolverMethod::GradientDescent,
        _ => return Err("Unknown solver method".into()),
    };
    let mut solver = ConstraintSolver::new().with_params(SolverParams {
        method,
        max_iterations: iterations,
        max_step: v
            .get("max_step")
            .map(|_| number(v, "max_step", 0.001, 8.))
            .transpose()?
            .unwrap_or(8.) as f32,
        ..Default::default()
    });
    for e in &f.entities {
        solver.add_entity(e.clone());
    }
    for id in &f.fixed {
        solver.fix_entity(*id);
    }
    for c in &f.constraints {
        solver
            .add_constraint(c.clone())
            .map_err(|e| format!("{kind}: invalid fixture: {e:?}"))?;
    }
    let mut before = draw::scene(&f.entities, "#8a94a8");
    draw::constraints(&mut before, &f.entities, &f.constraints, "#8a94a8");
    let affected = v
        .get("affected_entities")
        .map(|value| {
            let ids = value
                .as_array()
                .ok_or("affected_entities must be an array")?
                .iter()
                .map(|id| {
                    let i = usize::try_from(
                        id.as_u64()
                            .ok_or("Entity index must be an unsigned integer")?,
                    )
                    .map_err(|_| "Entity index exceeds platform range")?;
                    if i >= f.entities.len() {
                        return Err("Affected entity is out of range");
                    }
                    Ok(EntityId(i))
                })
                .collect::<Result<Vec<_>, _>>()?;
            if ids.is_empty() {
                return Err("Affected entity list must not be empty");
            }
            Ok(ids)
        })
        .transpose()?;
    let result = if let Some(target) = v.get("drag_target") {
        let index = v
            .get("drag_entity")
            .map(|id| id.as_u64().ok_or("drag_entity must be an unsigned index"))
            .transpose()?
            .unwrap_or(1);
        let index = usize::try_from(index).map_err(|_| "drag_entity exceeds platform range")?;
        if index >= f.entities.len() {
            return Err("Drag entity is out of range".into());
        }
        let p = target
            .as_array()
            .filter(|p| p.len() == 3)
            .ok_or("drag_target requires three finite coordinates")?;
        let coordinates = p
            .iter()
            .map(|x| {
                x.as_f64()
                    .filter(|x| x.is_finite() && x.abs() < 1000.)
                    .map(|x| x as f32)
                    .ok_or("Invalid drag coordinate")
            })
            .collect::<Result<Vec<_>, _>>()?;
        solver.solve_guided_affected_with_workspace(
            &[EntityId(index)],
            &[TransientSolveGoal::point_position(
                EntityId(index),
                XYZ::new(coordinates[0], coordinates[1], coordinates[2]),
            )],
            &mut ConstraintSolveWorkspace::default(),
        )
    } else if let Some(ids) = &affected {
        solver.solve_affected(ids)
    } else {
        solver.solve()
    }
    .map_err(|e| format!("{kind}: solver failure: {e:?}"))?;
    let after = (0..solver.entity_count())
        .map(|i| {
            solver
                .get_entity(EntityId(i))
                .cloned()
                .ok_or("Solver lost original entity")
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut scene = draw::scene(&after, "#00a878");
    draw::constraints(&mut scene, &after, &f.constraints, "#00a878");
    let spatial = before
        .lines
        .iter()
        .chain(&scene.lines)
        .flat_map(|line| &line.points)
        .any(|p| p[2].abs() > 1e-6);
    let dimension = if spatial { 3 } else { 2 };
    before.dimension = dimension;
    scene.dimension = dimension;
    let d = result.dof_analysis;
    let summary = json!({"constraint":kind,"converged":result.converged,"termination":format!("{:?}",result.termination),
        "normalized_residual":result.residual,"iterations":result.iterations,"dof_status":format!("{:?}",result.dof_status),
        "parameter_dof":{"total":d.total_dof,"fixed":d.fixed_dof,"rank":d.jacobian_rank,"remaining":d.remaining_dof,"redundant_equations":d.redundant_equations},
        "actual_methods":result.method_history.iter().map(|m|format!("{m:?}")).collect::<Vec<_>>(),"residual_history":result.residual_history,
        "per_constraint":result.constraint_residuals.iter().map(|c|json!({"index":c.constraint_index,"kind":c.name,"equations":c.equations,"residual":c.residual})).collect::<Vec<_>>(),
        "before_parameters":f.entities.iter().map(|e|e.to_params()).collect::<Vec<_>>(),"after_parameters":after.iter().map(|e|e.to_params()).collect::<Vec<_>>(),
        "constraint_types":f.constraints.iter().map(|c|c.kind_name()).collect::<Vec<_>>(),"scope":"Native parameter DOF; one finite input is not proof of global solver completeness"});
    let mut summary = summary;
    super::shape::append(&mut summary,&after,&f.constraints);
    super::length_fixture::append(&mut summary, &f.entities, &after, &f.constraints);
    super::derivative_diagnostics::append(&mut summary, &result);
    summary["fixed_entities"] = json!(f.fixed.iter().map(|id| id.0).collect::<Vec<_>>());
    summary["solve_scope"] = json!(if v.get("drag_target").is_some() {
        "guided-affected"
    } else if affected.is_some() {
        "affected"
    } else {
        "all"
    });
    summary["transient_goals"] = json!(
        result
            .transient_goal_residuals
            .iter()
            .map(|goal| goal.residual)
            .collect::<Vec<_>>()
    );
    summary["region_count"] = json!(result.region_count);
    if kind == "ChordSagitta" {
        super::chord::append(&mut scene, &mut summary, &after, v)?;
    }
    if kind == "CurveContinuity" && v.get("curve_a").is_some() {
        let scale = v["scale"].as_f64().ok_or("Missing scale")? as f32;
        summary["before_join"] = super::curve_pair::inspect(&mut before, &f.entities, scale)?;
        summary["join"] = super::curve_pair::inspect(&mut scene, &after, scale)?;
    }
    let frames = vec![
        Frame {
            title: "求解前 / Before solve".into(),
            summary: json!({"entities":f.entities.len()}),
            scene: before,
        },
        Frame {
            title: "求解后 / After solve".into(),
            summary: json!({"converged":result.converged,"residual":result.residual}),
            scene: scene.clone(),
        },
    ];
    Ok(Output {
        summary,
        scene,
        frames,
    })
}
