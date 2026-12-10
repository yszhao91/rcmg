//! NDT到通用最小二乘端口的适配；LM、线性代数及停止语义由原Optim负责。
use super::{NdtOptions, NdtReport, NdtScore, NdtTarget, evaluate, parameters};
use crate::pointcloud::{PointCloudError, numerics, rigid};
use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;
use rcmg_linalg::DenseMatrix;
use rcmg_optim::{
    LeastSquaresConfig, LeastSquaresMethod, LeastSquaresProblem, LeastSquaresWorkspace,
    try_solve_least_squares_problem,
};

struct Problem<'a> {
    target: &'a NdtTarget,
    source: Vec<XYZ<f64>>,
    width: f64,
}
impl LeastSquaresProblem for Problem<'_> {
    type Error = PointCloudError;
    type Jacobian = DenseMatrix;
    fn initial_parameters(&self) -> Result<Vec<f64>, Self::Error> {
        Ok(vec![0.; 6])
    }
    fn evaluate_residuals(&self, p: &[f64]) -> Result<Vec<f64>, Self::Error> {
        Ok(evaluate::evaluate(self.target, &self.source, p, self.width)?.residuals)
    }
    fn evaluate_jacobian(&self, p: &[f64]) -> Result<DenseMatrix, Self::Error> {
        let e = evaluate::evaluate(self.target, &self.source, p, self.width)?;
        DenseMatrix::new(
            self.source.len(),
            6,
            e.derivatives.into_iter().flatten().collect(),
        )
        .map_err(|_| PointCloudError::NumericalFailure)
    }
}

fn prepare<'a>(
    source: &[XYZ<f64>],
    target: &'a NdtTarget,
    initial: rcmg_core::Mat4<f64>,
    outlier: f64,
    maximum: usize,
) -> Result<Problem<'a>, PointCloudError> {
    if source.len() > maximum {
        return Err(PointCloudError::CapacityExceeded);
    }
    if source.len() < 3 {
        return Err(PointCloudError::InsufficientPoints);
    }
    if source.iter().any(|&p| !numerics::finite(p)) {
        return Err(PointCloudError::NonFiniteInput);
    }
    rigid::validate_rigid(&initial, f64::EPSILON)?;
    let width = evaluate::width(target.resolution, outlier)?;
    let source = source
        .iter()
        .map(|&p| parameters::normalize(target, rigid::transform_point(&initial, p)))
        .collect::<Result<_, _>>()?;
    Ok(Problem {
        source,
        target,
        width,
    })
}

impl NdtTarget {
    /// 对实际刚体矩阵求值；所有来源点均计入，不以丢弃未匹配点改善评分。
    /// 只求模型得分，不执行迭代；无覆盖时真实返回零响应。
    pub fn score(
        &self,
        source: &[XYZ<f64>],
        transform: rcmg_core::Mat4<f64>,
        outlier_ratio: f64,
        maximum_points: usize,
    ) -> Result<NdtScore, PointCloudError> {
        let p = prepare(source, self, transform, outlier_ratio, maximum_points)?;
        Ok(evaluate::evaluate(self, &p.source, &[0.; 6], p.width)?.score)
    }
}

/// 在已准备统计目标上局部最大化NDT响应，返回真实LM停止原因。
///
/// 初始或最终覆盖少于三个点明确拒绝；其余点保留常数未匹配惩罚。
/// 邻格集合变化处非光滑，初值、体素尺度及场景对称性会影响局部解；不是全局认证。
pub fn ndt(
    source: &[XYZ<f64>],
    target: &NdtTarget,
    o: NdtOptions,
) -> Result<NdtReport, PointCloudError> {
    if o.maximum_iterations == 0
        || [
            o.translation_tolerance_m,
            o.rotation_tolerance_rad,
            o.maximum_normalized_step,
        ]
        .iter()
        .any(|x| !x.is_finite() || *x <= 0.)
        || [o.gradient_tolerance, o.cost_tolerance]
            .iter()
            .any(|x| !x.is_finite() || *x < 0.)
    {
        return Err(PointCloudError::InvalidOptions);
    }
    let problem = prepare(
        source,
        target,
        o.initial_transform,
        o.outlier_ratio,
        o.maximum_points,
    )?;
    ensure_overlap(evaluate::evaluate(target, &problem.source, &[0.; 6], problem.width)?.score)?;
    let config = LeastSquaresConfig {
        method: LeastSquaresMethod::LevenbergMarquardt,
        max_iterations: o.maximum_iterations,
        residual_tolerance: 0.,
        gradient_tolerance: o.gradient_tolerance,
        cost_tolerance: o.cost_tolerance,
        step_tolerance: (o.translation_tolerance_m / target.resolution)
            .min(o.rotation_tolerance_rad),
        max_step: o.maximum_normalized_step,
        parameter_scales: Some(vec![1.; 6]),
        automatic_parameter_scaling: false,
        ..Default::default()
    };
    let optimization =
        try_solve_least_squares_problem(&problem, &config, &mut LeastSquaresWorkspace::default())?;
    let transform = parameters::Increment::new(&optimization.parameters)?
        .matrix(target, o.initial_transform)?;
    let score = target.score(source, transform, o.outlier_ratio, o.maximum_points)?;
    ensure_overlap(score)?;
    Ok(NdtReport {
        transform,
        score,
        optimization,
    })
}
fn ensure_overlap(score: NdtScore) -> Result<(), PointCloudError> {
    if score.matched_points == 0 {
        Err(PointCloudError::NoCorrespondences)
    } else if score.matched_points < 3 {
        Err(PointCloudError::InsufficientCorrespondences)
    } else {
        Ok(())
    }
}
