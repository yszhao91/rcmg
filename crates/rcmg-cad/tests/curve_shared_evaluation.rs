//! 公共真实求解链与作者几何核对；直线长度可独立解析，不用残差自身证明正确。
use rcmg_cad::constraints::{Constraint, ConstraintSolver, GeometricEntity};
use rcmg_curve::ParametricCurve;

fn solve(initial_m: f32, fixed: bool) -> (f32, bool, f32) {
    let mut curve = ParametricCurve::Line {
        start: Default::default(),
        end: Default::default(),
    };
    if let ParametricCurve::Line { end, .. } = &mut curve {
        end.x = initial_m;
    }
    let mut solver = ConstraintSolver::new();
    let id = solver.add_entity(GeometricEntity::Curve(curve));
    if fixed {
        solver.fix_entity(id);
    }
    solver
        .add_constraint(Constraint::CurveLength {
            curve: id,
            length: 1.0,
        })
        .unwrap();
    let result = solver.solve().unwrap();
    let GeometricEntity::Curve(ParametricCurve::Line { start, end }) =
        solver.get_entity(id).unwrap()
    else {
        panic!("原作者曲线类型改变");
    };
    // 仅使用原端点间距离；不复用被测弧长积分，也不以求解器收敛标志作为oracle。
    (
        (end.x - start.x)
            .hypot(end.y - start.y)
            .hypot(end.z - start.z),
        result.converged,
        result.residual,
    )
}

#[test]
fn already_valid_fixed_unit_line_must_satisfy_exact_length_constraint() {
    let (length_m, converged, residual) = solve(1.0, true);
    assert!(
        converged && residual <= 1e-6,
        "正确的固定1 m线段被拒绝：{residual}"
    );
    assert_eq!(length_m, 1.0);
}

#[test]
fn solved_curve_author_must_have_the_requested_line_length() {
    let (length_m, converged, residual) = solve(0.5, false);
    assert!(converged && residual <= 1e-5, "未收敛：{residual}");
    assert!(
        (length_m - 1.0).abs() < 1e-5,
        "假收敛，实际作者线长={length_m} m"
    );
}
