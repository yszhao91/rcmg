//! 商业准入使用的统一草图约束求解器算法矩阵。

use rcmg_cad::constraints::solver::{ConstraintSolveWorkspace, TransientSolveGoal};
use rcmg_cad::constraints::{
    Constraint, ConstraintAxis, ConstraintSolver, GeometricEntity, SolverMethod, SolverParams,
};
use rcmg_core::XYZ;
use serde_json::json;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const FEASIBILITY: f32 = 1.0e-4;
const FULL_WARMUP_COUNT: usize = 3;
const FULL_SAMPLE_COUNT: usize = 10;
const LOCAL_WARMUP_COUNT: usize = 5;
const LOCAL_SAMPLE_COUNT: usize = 30;

fn point(solver: &ConstraintSolver, id: rcmg_cad::constraints::EntityId) -> XYZ<f32> {
    match solver.get_entity(id) {
        Some(GeometricEntity::Point(point)) => *point,
        value => panic!("期望点实体，实际为 {value:?}"),
    }
}

#[test]
fn every_public_least_squares_method_solves_the_same_geometric_contract() {
    for method in [
        SolverMethod::Auto,
        SolverMethod::Newton,
        SolverMethod::GaussNewton,
        SolverMethod::LevenbergMarquardt,
        SolverMethod::DogLeg,
        SolverMethod::GradientDescent,
    ] {
        let mut solver = ConstraintSolver::new().with_params(SolverParams {
            method,
            max_iterations: 500,
            max_step: 8.0,
            ..SolverParams::default()
        });
        let anchor = solver.add_entity(GeometricEntity::Point(XYZ::new(0.0, 0.0, 0.0)));
        let moving = solver.add_entity(GeometricEntity::Point(XYZ::new(2.0, 1.0, 0.5)));
        solver.fix_entity(anchor);
        for constraint in [
            Constraint::Distance {
                entity_a: anchor,
                entity_b: moving,
                distance: 5.0,
            },
            Constraint::HorizontalPoints {
                point_a: anchor,
                point_b: moving,
            },
            Constraint::LockCoordinate {
                entity: moving,
                axis: ConstraintAxis::Z,
                value: 0.0,
            },
        ] {
            solver
                .add_constraint(constraint)
                .expect("几何约束应满足统一输入合同");
        }

        let result = solver.solve().expect("求解器不得发生数值故障");
        assert!(result.converged, "method={method:?}, result={result:#?}");
        assert!(result.residual <= FEASIBILITY, "method={method:?}");
        assert!(!result.method_history.is_empty(), "method={method:?}");
        if method == SolverMethod::Auto {
            assert!(
                result
                    .method_history
                    .iter()
                    .all(|used| *used != SolverMethod::Auto),
                "自动策略必须记录实际算法"
            );
        } else {
            assert!(
                result.method_history.contains(&method),
                "显式算法必须进入执行历史: requested={method:?}, history={:?}",
                result.method_history
            );
        }
        let solved = point(&solver, moving);
        assert!((solved.x - 5.0).abs() <= FEASIBILITY);
        assert!(solved.y.abs() <= FEASIBILITY);
        assert!(solved.z.abs() <= FEASIBILITY);
    }
}

#[test]
fn hierarchical_method_uses_remaining_dof_without_breaking_hard_constraints() {
    let mut solver = ConstraintSolver::new();
    let anchor = solver.add_entity(GeometricEntity::Point(XYZ::new(0.0, 0.0, 0.0)));
    let moving = solver.add_entity(GeometricEntity::Point(XYZ::new(5.0, 0.0, 0.0)));
    solver.fix_entity(anchor);
    solver
        .add_constraint(Constraint::Distance {
            entity_a: anchor,
            entity_b: moving,
            distance: 5.0,
        })
        .expect("定长约束应有效");

    let result = solver
        .solve_guided_affected_with_workspace(
            &[moving],
            &[TransientSolveGoal::point_position(
                moving,
                XYZ::new(3.0, 4.0, 0.0),
            )],
            &mut ConstraintSolveWorkspace::default(),
        )
        .expect("分层交互目标应可求解");
    assert!(result.converged, "result={result:#?}");
    assert!(result.residual <= FEASIBILITY);
    assert!(result.method_history.contains(&SolverMethod::Hierarchical));
    assert!(result.transient_goal_residuals[0].residual <= FEASIBILITY);
    assert!((point(&solver, moving) - XYZ::new(3.0, 4.0, 0.0)).length() <= FEASIBILITY);
}

#[test]
fn release_scale_metrics_cover_full_and_local_region_solves() {
    let Some(path) = std::env::var_os("XOR_RELEASE_METRICS_PATH") else {
        return;
    };
    let (mut baseline, affected) = release_scale_model();
    let regions = baseline.constraint_regions();
    assert_eq!(baseline.entity_count(), 500);
    assert_eq!(baseline.constraint_count(), 1_000);
    assert_eq!(regions.len(), 250);

    let mut full_workspace = ConstraintSolveWorkspace::default();
    let mut full_samples = Vec::with_capacity(FULL_SAMPLE_COUNT);
    for sample in 0..(FULL_WARMUP_COUNT + FULL_SAMPLE_COUNT) {
        let mut solver = baseline.clone();
        let started = Instant::now();
        let result = solver
            .solve_with_workspace(&mut full_workspace)
            .expect("500 图元全量求解不得数值失败");
        let milliseconds = started.elapsed().as_secs_f64() * 1_000.0;
        assert!(result.converged, "全量样本 {sample} 未收敛: {result:#?}");
        assert_eq!(result.region_count, 250);
        if sample >= FULL_WARMUP_COUNT {
            full_samples.push(milliseconds);
        }
    }

    let mut local_workspace = ConstraintSolveWorkspace::default();
    let mut local_samples = Vec::with_capacity(LOCAL_SAMPLE_COUNT);
    for sample in 0..(LOCAL_WARMUP_COUNT + LOCAL_SAMPLE_COUNT) {
        let mut solver = baseline.clone();
        let started = Instant::now();
        let result = solver
            .solve_affected_with_workspace(&[affected], &mut local_workspace)
            .expect("单区域局部求解不得数值失败");
        let milliseconds = started.elapsed().as_secs_f64() * 1_000.0;
        assert!(result.converged, "局部样本 {sample} 未收敛: {result:#?}");
        assert_eq!(result.region_count, 1);
        if sample >= LOCAL_WARMUP_COUNT {
            local_samples.push(milliseconds);
        }
    }

    local_samples.sort_by(f64::total_cmp);
    let local_p95 = local_samples[(LOCAL_SAMPLE_COUNT * 95).div_ceil(100) - 1];
    let full_max = full_samples.iter().copied().fold(0.0_f64, f64::max);
    let document = json!({
        "metrics": [
            {
                "id": "full_solve_same_scale_ms",
                "value": full_max,
                "unit": "milliseconds",
                "statistic": "maximum",
                "sample_count": FULL_SAMPLE_COUNT,
                "warmup_count": FULL_WARMUP_COUNT,
                "scenario": "500_geometry_1000_constraints_250_regions"
            },
            {
                "id": "local_solve_500_geometry_1000_constraints_p95_ms",
                "value": local_p95,
                "unit": "milliseconds",
                "statistic": "p95",
                "sample_count": LOCAL_SAMPLE_COUNT,
                "warmup_count": LOCAL_WARMUP_COUNT,
                "scenario": "500_geometry_1000_constraints_single_affected_region"
            }
        ]
    });
    write_metrics(
        Path::new(&path),
        &serde_json::to_vec_pretty(&document).unwrap(),
    );
}

fn release_scale_model() -> (ConstraintSolver, rcmg_cad::constraints::EntityId) {
    let mut solver = ConstraintSolver::new().with_params(SolverParams {
        method: SolverMethod::Auto,
        max_iterations: 100,
        max_step: 8.0,
        ..SolverParams::default()
    });
    let mut affected = None;
    for region in 0..250 {
        let x = region as f32 * 20.0;
        let y = (region % 17) as f32 * 10.0;
        let anchor = solver.add_entity(GeometricEntity::Point(XYZ::new(x, y, 0.0)));
        let moving = solver.add_entity(GeometricEntity::Point(XYZ::new(x + 3.0, y + 4.0, 0.25)));
        solver.fix_entity(anchor);
        for constraint in [
            Constraint::Distance {
                entity_a: anchor,
                entity_b: moving,
                distance: 5.0,
            },
            Constraint::HorizontalPoints {
                point_a: anchor,
                point_b: moving,
            },
            Constraint::LockCoordinate {
                entity: moving,
                axis: ConstraintAxis::X,
                value: x + 5.0,
            },
            Constraint::LockCoordinate {
                entity: moving,
                axis: ConstraintAxis::Z,
                value: 0.0,
            },
        ] {
            solver.add_constraint(constraint).unwrap();
        }
        affected.get_or_insert(moving);
    }
    (solver, affected.unwrap())
}

fn write_metrics(path: &Path, bytes: &[u8]) {
    assert!(
        !path.exists(),
        "指标文件必须由本次运行独占: {}",
        path.display()
    );
    if let Some(parent) = path.parent().filter(|value| !value.as_os_str().is_empty()) {
        fs::create_dir_all(parent).unwrap();
    }
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let temporary = path.with_extension(format!("{}-{nonce}.tmp", std::process::id()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .unwrap();
    file.write_all(bytes).unwrap();
    file.sync_all().unwrap();
    fs::rename(temporary, path).unwrap();
}
