//! 受预算约束的一次性系统求解。原生实体与关系直接复用原类型，索引自零起。
use super::{Constraint, ConstraintSolver, EntityId, GeometricEntity};
use rcmg_curve::ParametricCurve;
use serde::{Deserialize, Serialize};

/// 脚本、命令行和工具协议共用输入。长度 m，角度 rad，参数遵循原生曲线域。
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ConstraintSystem {
    /// 按数组顺序赋予实体索引。每次请求最多 128 个实体、384 个标量。
    pub entities: Vec<GeometricEntity>,
    /// 固定的实体索引。重复固定与越界均返回错误。
    #[serde(default)]
    pub fixed: Vec<EntityId>,
    /// 最多 256 个原生关系。顺序决定诊断中的约束索引。
    pub constraints: Vec<Constraint>,
}
/// 单次求解回执。未收敛时结果仅用于诊断，不应自动写回作者文档。
#[derive(Debug, Serialize)]
pub struct ConstraintSolution {
    /// 与输入索引一一对应的求解候选。
    pub entities: Vec<GeometricEntity>,
    /// 是否达到原求解器收敛条件。
    pub converged: bool,
    /// 终止原因。
    pub termination: String,
    /// 迭代次数。
    pub iterations: usize,
    /// 最终无量纲残差。
    pub residual: f32,
    /// 剩余自由度。
    pub remaining_dof: usize,
    /// 冗余方程数。
    pub redundant_equations: usize,
    /// 残差方程数。
    pub equations: usize,
}
impl ConstraintSystem {
    /// 给 CLI、MCP 和脚本共用的形状参数说明。字段和枚举从原关系表读取。
    pub fn shape_inputs() -> std::collections::BTreeMap<&'static str, &'static str> {
        std::collections::BTreeMap::from([
            (
                "CurveWeight",
                "RationalQuadratic index 1 or zero-based BSpline weight. Use a positive non-periodic Parameter interval. Fix the parameter to drive a weight, or leave it free to recover the weight.",
            ),
            (
                "NormalAxis",
                "Circle, Arc, Curve.Circle or Curve.CircularArc. A Line from start to end specifies the unit normal. Its length does not set the radius.",
            ),
            (
                "CurveDirection",
                "Use the native curve Parameter. Align the tangent to a Line from start to end using Same, Opposite or Any. The line need not pass through the curve.",
            ),
        ])
    }

    /// 在临时求解器中处理本次输入。未开始迭代时的错误附带原数组位置。
    pub fn solve(self) -> Result<ConstraintSolution, String> {
        let n = self.entities.len();
        if !(1..=128).contains(&n) || self.constraints.len() > 256 || self.fixed.len() > n {
            return Err(
                "Expected 1..128 entities, <=256 constraints and <=1 fix per entity".into(),
            );
        }
        let mut solver = ConstraintSolver::new();
        // 关系激活的无量纲列也要占用同一请求的 384 标量预算。
        let mut scalars: usize = super::types::Shape::layout(n, &self.constraints, &self.fixed)
            .iter()
            .map(super::types::Shape::count)
            .sum();
        for (i, e) in self.entities.into_iter().enumerate() {
            let allowed = match &e {
                GeometricEntity::Curve(ParametricCurve::BSpline {
                    degree,
                    control_points,
                    ..
                }) => *degree <= 32 && control_points.len() <= 128,
                GeometricEntity::Curve(ParametricCurve::Bezier { control_points }) => {
                    control_points.len() <= 128
                }
                GeometricEntity::Parameter(p) => (p.minimum..=p.maximum).contains(&p.value),
                _ => true,
            };
            if !allowed || !e.is_valid() {
                return Err(format!(
                    "entities[{i}] invalid geometry, domain or curve budget"
                ));
            }
            scalars += e.dof_count();
            if scalars > 384 {
                return Err("Scalar budget 384 exceeded".into());
            }
            solver.add_entity(e);
        }
        let mut fixed = vec![false; n];
        for (i, id) in self.fixed.into_iter().enumerate() {
            if id.0 >= n || fixed[id.0] {
                return Err(format!("fixed[{i}] duplicate or missing entity {}", id.0));
            }
            fixed[id.0] = true;
            solver.fix_entity(id);
        }
        for (i, c) in self.constraints.into_iter().enumerate() {
            solver
                .add_constraint(c)
                .map_err(|e| format!("constraints[{i}] {e:?}"))?;
        }
        let r = solver.solve().map_err(|e| format!("solve {e:?}"))?;
        let entities = (0..n)
            .map(|i| {
                solver
                    .get_entity(EntityId(i))
                    .cloned()
                    .filter(GeometricEntity::is_valid)
                    .ok_or_else(|| format!("invalid result entities[{i}]"))
            })
            .collect::<Result<_, _>>()?;
        if !r.residual.is_finite() {
            return Err("Nonfinite residual".into());
        }
        Ok(ConstraintSolution {
            entities,
            converged: r.converged,
            iterations: r.iterations,
            residual: r.residual,
            termination: format!("{:?}", r.termination),
            remaining_dof: r.dof_analysis.remaining_dof,
            equations: r.dof_analysis.equation_count,
            redundant_equations: r.dof_analysis.redundant_equations,
        })
    }
}
