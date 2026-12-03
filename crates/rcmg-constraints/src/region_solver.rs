//! 区域约束到统一非线性最小二乘核心的适配。

use rcmg_linalg::SparseMatrixError;
use rcmg_optim::least_squares::SparseJacobian;
use rcmg_optim::{
    try_solve_least_squares_problem, LeastSquaresConfig, LeastSquaresMethod, LeastSquaresProblem,
    LeastSquaresResult, LeastSquaresWorkspace, RobustLoss, SolveIntent,
};

use crate::{
    ConstraintBlockSpec, ConstraintIncidenceGraph, ConstraintRegion, SparseJacobianPattern,
    SparseJacobianPatternError, VariableBlockSpec,
};

/// 求解后何时把参数写回领域模型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionCommitPolicy {
    ConvergedOnly,
    BestEffort,
    Never,
}

/// 不暴露具体算法名称的区域求解配置。
#[derive(Debug, Clone)]
pub struct RegionSolveOptions {
    pub intent: SolveIntent,
    pub max_iterations: usize,
    pub residual_tolerance: f64,
    pub gradient_tolerance: f64,
    pub step_tolerance: f64,
    pub cost_tolerance: f64,
    pub max_step: f64,
    pub parameter_scales: Option<Vec<f64>>,
    pub residual_scales: Option<Vec<f64>>,
    pub robust_loss: RobustLoss,
    pub commit_policy: RegionCommitPolicy,
}

impl Default for RegionSolveOptions {
    fn default() -> Self {
        let defaults = LeastSquaresConfig::default();
        Self {
            intent: SolveIntent::Rebuild,
            max_iterations: defaults.max_iterations,
            residual_tolerance: defaults.residual_tolerance,
            gradient_tolerance: defaults.gradient_tolerance,
            step_tolerance: defaults.step_tolerance,
            cost_tolerance: defaults.cost_tolerance,
            max_step: defaults.max_step,
            parameter_scales: None,
            residual_scales: None,
            robust_loss: RobustLoss::None,
            commit_policy: RegionCommitPolicy::ConvergedOnly,
        }
    }
}

/// 一个区域约束问题对求解器提供的最小接口。
pub trait RegionConstraintProblem {
    type Error;

    fn graph(&self) -> &ConstraintIncidenceGraph;
    fn region(&self) -> &ConstraintRegion;
    fn variable_blocks(&self) -> &[VariableBlockSpec];
    fn constraint_blocks(&self) -> &[ConstraintBlockSpec];
    fn initial_parameters(&self) -> Result<Vec<f64>, Self::Error>;

    /// 按 `ConstraintBlockSpec` 的稳定顺序写满残差。
    fn evaluate_residuals(
        &self,
        parameters: &[f64],
        residuals: &mut [f64],
    ) -> Result<(), Self::Error>;

    /// 按 `SparseJacobianPattern::blocks` 和块内行主序写满数值。
    fn evaluate_jacobian_blocks(
        &self,
        parameters: &[f64],
        pattern: &SparseJacobianPattern,
        values: &mut [f64],
    ) -> Result<(), Self::Error>;

    fn commit_parameters(&mut self, parameters: &[f64]) -> Result<(), Self::Error>;
}

/// 区域求解装配或领域评估错误。
#[derive(Debug, Clone, PartialEq)]
pub enum RegionSolveError<E> {
    Pattern(SparseJacobianPatternError),
    InitialParameters(E),
    InitialParameterCount { expected: usize, actual: usize },
    Evaluation(E),
    JacobianAssembly(SparseMatrixError),
    Commit(E),
}

#[derive(Debug, Clone)]
struct RegionPatternCache {
    graph_revision: u64,
    region_variables: Vec<crate::VariableNodeId>,
    region_constraints: Vec<crate::ConstraintNodeId>,
    variables: Vec<VariableBlockSpec>,
    constraints: Vec<ConstraintBlockSpec>,
    pattern: SparseJacobianPattern,
}

/// 可跨拖拽帧和重复重建复用区域模式及线性符号分析的工作区。
#[derive(Default)]
pub struct RegionSolveWorkspace {
    pattern: Option<RegionPatternCache>,
    optimizer: LeastSquaresWorkspace,
}

/// 统一求解结果和区域级诊断。
#[derive(Debug, Clone)]
pub struct RegionSolveReport {
    pub graph_revision: u64,
    pub variable_count: usize,
    pub constraint_count: usize,
    pub committed: bool,
    pub pattern_reused: bool,
    pub result: LeastSquaresResult,
}

/// 自动选择 Dog-Leg、Newton、Gauss-Newton、LM 或安全回退求解区域。
pub fn solve_constraint_region<P: RegionConstraintProblem>(
    problem: &mut P,
    options: &RegionSolveOptions,
) -> Result<RegionSolveReport, RegionSolveError<P::Error>> {
    let mut workspace = RegionSolveWorkspace::default();
    solve_constraint_region_with_workspace(problem, options, &mut workspace)
}

/// 使用持久区域工作区执行统一非线性约束求解。
pub fn solve_constraint_region_with_workspace<P: RegionConstraintProblem>(
    problem: &mut P,
    options: &RegionSolveOptions,
    workspace: &mut RegionSolveWorkspace,
) -> Result<RegionSolveReport, RegionSolveError<P::Error>> {
    let (pattern, pattern_reused) = pattern_for(problem, workspace)?;

    let config = LeastSquaresConfig {
        method: LeastSquaresMethod::Auto,
        intent: options.intent,
        max_iterations: options.max_iterations,
        residual_tolerance: options.residual_tolerance,
        gradient_tolerance: options.gradient_tolerance,
        step_tolerance: options.step_tolerance,
        cost_tolerance: options.cost_tolerance,
        max_step: options.max_step,
        parameter_scales: options.parameter_scales.clone(),
        residual_scales: options.residual_scales.clone(),
        robust_loss: options.robust_loss,
        ..LeastSquaresConfig::default()
    };

    let adapter = RegionLeastSquaresProblem {
        source: &*problem,
        pattern: &pattern,
    };
    let result = try_solve_least_squares_problem(&adapter, &config, &mut workspace.optimizer)?;

    let should_commit = match options.commit_policy {
        RegionCommitPolicy::ConvergedOnly => result.converged(),
        RegionCommitPolicy::BestEffort => true,
        RegionCommitPolicy::Never => false,
    };
    if should_commit {
        problem
            .commit_parameters(&result.parameters)
            .map_err(RegionSolveError::Commit)?;
    }
    Ok(RegionSolveReport {
        graph_revision: pattern.graph_revision(),
        variable_count: problem.region().variables.len(),
        constraint_count: problem.region().constraints.len(),
        committed: should_commit,
        pattern_reused,
        result,
    })
}

fn pattern_for<P: RegionConstraintProblem>(
    problem: &P,
    workspace: &mut RegionSolveWorkspace,
) -> Result<(SparseJacobianPattern, bool), RegionSolveError<P::Error>> {
    let revision = problem.graph().revision();
    if let Some(cache) = &workspace.pattern {
        if cache.graph_revision == revision
            && cache.region_variables == problem.region().variables
            && cache.region_constraints == problem.region().constraints
            && cache.variables == problem.variable_blocks()
            && cache.constraints == problem.constraint_blocks()
        {
            return Ok((cache.pattern.clone(), true));
        }
    }
    let pattern = SparseJacobianPattern::from_region(
        problem.graph(),
        problem.region(),
        problem.variable_blocks(),
        problem.constraint_blocks(),
    )
    .map_err(RegionSolveError::Pattern)?;
    workspace.pattern = Some(RegionPatternCache {
        graph_revision: revision,
        region_variables: problem.region().variables.clone(),
        region_constraints: problem.region().constraints.clone(),
        variables: problem.variable_blocks().to_vec(),
        constraints: problem.constraint_blocks().to_vec(),
        pattern: pattern.clone(),
    });
    Ok((pattern, false))
}

struct RegionLeastSquaresProblem<'a, P> {
    source: &'a P,
    pattern: &'a SparseJacobianPattern,
}

impl<P: RegionConstraintProblem> LeastSquaresProblem for RegionLeastSquaresProblem<'_, P> {
    type Error = RegionSolveError<P::Error>;
    type Jacobian = SparseJacobian;

    fn initial_parameters(&self) -> Result<Vec<f64>, Self::Error> {
        let parameters = self
            .source
            .initial_parameters()
            .map_err(RegionSolveError::InitialParameters)?;
        if parameters.len() != self.pattern.column_count() {
            return Err(RegionSolveError::InitialParameterCount {
                expected: self.pattern.column_count(),
                actual: parameters.len(),
            });
        }
        Ok(parameters)
    }

    fn evaluate_residuals(&self, parameters: &[f64]) -> Result<Vec<f64>, Self::Error> {
        let mut residuals = vec![0.0; self.pattern.row_count()];
        self.source
            .evaluate_residuals(parameters, &mut residuals)
            .map_err(RegionSolveError::Evaluation)?;
        Ok(residuals)
    }

    fn evaluate_jacobian(&self, parameters: &[f64]) -> Result<Self::Jacobian, Self::Error> {
        let mut values = vec![0.0; self.pattern.value_count()];
        self.source
            .evaluate_jacobian_blocks(parameters, self.pattern, &mut values)
            .map_err(RegionSolveError::Evaluation)?;
        let blocks = self
            .pattern
            .assemble_variable_blocks(&values)
            .map_err(RegionSolveError::JacobianAssembly)?;
        SparseJacobian::from_variable_blocks(blocks).map_err(RegionSolveError::JacobianAssembly)
    }
}
