//! 几何约束求解器的公共契约与可持久状态。

use alloc::vec::Vec;
use rcmg_optim::least_squares::{LeastSquaresMethod, TerminationReason};
use rcmg_optim::solver_policy::{SolveIntent, SolverSelectionReason};

use super::super::types::{Constraint, EntityId, GeometricEntity};
use super::diagnostics::{
    ConstraintResidual, DOFAnalysis, HessianDiagnostic, JacobianDiagnostic, RegionDiagnostic,
};
use super::graph::ConstraintGraph;
use super::guidance::TransientGoalResidual;

/// 默认无量纲硬约束可行性容差。
///
/// 优化器可以用更严格的停止容差继续改善数值解，但 CAD 层对几何是否可提交
/// 必须使用独立且统一的工程可行性合同。
pub const DEFAULT_FEASIBILITY_TOLERANCE: f32 = 1.0e-4;

/// 约束求解参数。
#[derive(Debug, Clone)]
pub struct SolverParams {
    /// 专家级算法覆盖；普通建模保持 `Auto`。
    pub method: LeastSquaresMethod,
    /// 用户级求解意图，由自动策略转换为实际算法。
    pub intent: SolveIntent,
    /// 最大迭代次数。
    pub max_iterations: usize,
    /// 残差收敛阈值。
    pub tolerance: f32,
    /// 最终硬约束残差的工程可行性阈值。
    pub feasibility_tolerance: f32,
    /// 中心有限差分步长。
    pub finite_diff_step: f32,
    /// LM 初始阻尼。
    pub damping: f32,
    /// Dog-Leg 初始信赖域半径。
    pub trust_radius: f32,
    /// 参数步长上限。
    pub max_step: f32,
    /// 线性系统正则项。
    pub linear_damping: f32,
    /// 梯度收敛阈值。
    pub gradient_tolerance: f32,
    /// 参数步长收敛阈值。
    pub step_tolerance: f32,
    /// 欠约束零空间中保持求解前参数状态的软偏好权重。
    ///
    /// 该权重只参与数值选解，不计入约束秩、冲突或最终硬约束残差。
    pub state_preference_weight: f32,
    /// 瞬态交互目标相对硬约束的基础权重。
    ///
    /// 目标只在硬约束剩余自由度中主导选解；较低权重避免完全约束模型为追逐鼠标
    /// 而破坏正式约束。单个目标的相对权重在 `TransientSolveGoal` 中表达。
    pub transient_goal_weight: f32,
}

impl Default for SolverParams {
    fn default() -> Self {
        Self {
            method: LeastSquaresMethod::Auto,
            intent: SolveIntent::Rebuild,
            max_iterations: 120,
            tolerance: 1.0e-5,
            feasibility_tolerance: DEFAULT_FEASIBILITY_TOLERANCE,
            finite_diff_step: 1.0e-4,
            damping: 1.0e-3,
            trust_radius: 1.0,
            max_step: 2.0,
            linear_damping: 1.0e-8,
            gradient_tolerance: 1.0e-7,
            step_tolerance: 1.0e-8,
            state_preference_weight: 1.0e-6,
            transient_goal_weight: 1.0,
        }
    }
}

/// 自由度状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DOFStatus {
    /// 雅可比秩覆盖全部自由参数。
    FullyConstrained,
    /// 尚未约束的自由度数量。
    UnderConstrained(usize),
    /// 冗余或冲突方程数量。
    OverConstrained(usize),
}

/// 单区域求解结果。
#[derive(Debug, Clone)]
pub struct RegionSolveResult {
    /// 连通区域序号。
    pub region_id: usize,
    /// 区域包含的全局实体。
    pub entity_ids: Vec<EntityId>,
    /// 区域包含的全局约束索引。
    pub constraint_indices: Vec<usize>,
    /// 区域求解结果。
    pub result: SolveResult,
}

/// 约束求解结果。
#[derive(Debug, Clone)]
pub struct SolveResult {
    /// 执行的总迭代次数。
    pub iterations: usize,
    /// 最终整体无量纲硬约束残差。
    pub residual: f32,
    /// 接受步骤的无量纲残差历史。
    pub residual_history: Vec<f32>,
    /// 是否达到收敛条件。
    pub converged: bool,
    /// 终止原因。
    pub termination: TerminationReason,
    /// 每轮实际使用的算法，仅用于诊断和审计。
    pub method_history: Vec<LeastSquaresMethod>,
    /// 每轮算法选择或回退原因。
    pub strategy_reasons: Vec<SolverSelectionReason>,
    /// 自由度状态。
    pub dof_status: DOFStatus,
    /// 本次求解最终状态的完整自由度与数值秩分析。
    ///
    /// `dof_status` 是为兼容既有消费者保留的镜像；新消费者应优先读取本字段，
    /// 避免为取得计数再次构造 Jacobian。
    pub dof_analysis: DOFAnalysis,
    /// 求解区域数量。
    pub region_count: usize,
    /// 单约束残差诊断。
    pub constraint_residuals: Vec<ConstraintResidual>,
    /// 每个连通区域的结构化诊断。
    pub region_diagnostics: Vec<RegionDiagnostic>,
    /// 每个连通区域的 Jacobian 来源、降级和稀疏性诊断。
    pub jacobian_diagnostics: Vec<JacobianDiagnostic>,
    /// 每个连通区域的 Hessian 来源与二阶评估诊断。
    pub hessian_diagnostics: Vec<HessianDiagnostic>,
    /// 瞬态交互目标的实际命中误差；不参与硬约束收敛判定。
    pub transient_goal_residuals: Vec<TransientGoalResidual>,
}

/// 求解错误。
#[derive(Debug, Clone)]
pub enum ConstraintError {
    /// Curve Owner拒绝冻结系数布局，保留原失败分类。
    CurveLayout(rcmg_curve::nurbs::NurbsLayoutError),
    /// Curve Owner投影失败；源回调错误已还原，不产生递归错误数据。
    CurveProjection(rcmg_curve::nurbs::NurbsProjectionError<core::convert::Infallible>),
    /// Calculus Owner拒绝弧长求积；回调错误另按原ConstraintError传播。
    CurveIntegration(rcmg_calculus::integrate::IntegrationError<core::convert::Infallible>),
    /// 输入缺失或维度错误。
    InvalidInput(&'static str),
    /// 约束引用不存在的实体。
    InvalidEntity(EntityId),
    /// 约束与实体类型不兼容。
    InvalidConstraint(&'static str),
    /// 数值过程无法产生有限结果。
    NumericalFailure,
}

/// 支持区域拆分和统一算法策略的几何约束求解器。
#[derive(Debug, Clone)]
pub struct ConstraintSolver {
    /// 当前几何实体。
    pub(super) entities: Vec<GeometricEntity>,
    /// 当前几何约束。
    pub(super) constraints: Vec<Constraint>,
    pub(super) fixed_entity_ids: Vec<EntityId>,
    pub(super) params: SolverParams,
    pub(super) graph: ConstraintGraph,
}

impl Default for ConstraintSolver {
    fn default() -> Self {
        Self::new()
    }
}

impl ConstraintSolver {
    /// 创建空求解器。
    pub fn new() -> Self {
        Self {
            entities: Vec::new(),
            constraints: Vec::new(),
            fixed_entity_ids: Vec::new(),
            params: SolverParams::default(),
            graph: ConstraintGraph::new(),
        }
    }
    /// 覆盖统一求解配置。
    pub fn with_params(mut self, params: SolverParams) -> Self {
        self.params = params;
        self
    }
    /// 添加实体并返回稳定索引。
    pub fn add_entity(&mut self, entity: GeometricEntity) -> EntityId {
        let id = EntityId(self.entities.len());
        self.entities.push(entity);
        self.graph.insert_entity(id);
        id
    }
    /// 当前实体数量。
    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }
    /// 当前约束数量。
    pub fn constraint_count(&self) -> usize {
        self.constraints.len()
    }
    /// 读取求解后的实体。
    pub fn get_entity(&self, id: EntityId) -> Option<&GeometricEntity> {
        self.entities.get(id.0)
    }
    /// 固定实体的全部参数。
    pub fn fix_entity(&mut self, id: EntityId) {
        if id.0 < self.entities.len() && !self.fixed_entity_ids.contains(&id) {
            self.fixed_entity_ids.push(id);
        }
    }
    /// 校验实体引用后添加约束。
    pub fn add_constraint(&mut self, constraint: Constraint) -> Result<(), ConstraintError> {
        for id in constraint.entity_ids() {
            if id.0 >= self.entities.len() {
                return Err(ConstraintError::InvalidEntity(id));
            }
        }
        if let Some(message) = constraint.validation_error(&self.entities) {
            return Err(ConstraintError::InvalidConstraint(message));
        }
        let constraint = if let Constraint::Fixed { entity } = constraint {
            self.fix_entity(entity);
            Constraint::Fixed { entity }
        } else {
            constraint
        };
        let index = self.constraints.len();
        self.graph
            .insert_constraint(index, &constraint)
            .map_err(|error| match error {
                super::graph::ConstraintGraphEditError::UnknownEntity(entity) => {
                    ConstraintError::InvalidEntity(entity)
                }
                super::graph::ConstraintGraphEditError::UnknownConstraint(_)
                | super::graph::ConstraintGraphEditError::Incidence(_) => {
                    ConstraintError::InvalidConstraint("约束图拒绝了候选关联")
                }
            })?;
        self.constraints.push(constraint);
        Ok(())
    }
}

impl SolverParams {
    /// 判断最终无量纲硬约束残差是否满足可提交的工程精度。
    pub(crate) fn accepts_residual(&self, residual: f64) -> bool {
        residual.is_finite()
            && self.feasibility_tolerance.is_finite()
            && self.feasibility_tolerance > 0.0
            && residual <= f64::from(self.feasibility_tolerance)
    }
}
