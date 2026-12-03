//! 过约束检测流程编排。

mod input;

use super::{
    jacobian::{active_dof_count, build_full_jacobian},
    model::{ConstraintSystemAnalysis, RankAnalysisMethod},
    rank_analysis::{
        compute_svd, partition_constraint_rows, partition_row_permutation,
        qr_rank_with_row_pivoting,
    },
};
use crate::{constraint::Constraint, inertia::RigidBodyState};
use alloc::vec::Vec;
use rcmg_linalg::LinearAlgebraError;

/// 使用公共秩揭示分解分析约束系统。
#[derive(Debug, Clone)]
pub struct ConstraintSystemDetector {
    /// 分解相对阈值，须有限且位于(0,1)；兼容SVDResult秩查询仍用此绝对阈值。
    pub tolerance: f32,
    /// 是否返回真实行主元划分的详细索引。
    pub detailed_analysis: bool,
    /// 采用公共QR或SVD核。
    pub rank_method: RankAnalysisMethod,
    /// SVD最大扫描次数；SVD模式下必须非零。
    pub svd_max_iterations: usize,
}

impl Default for ConstraintSystemDetector {
    fn default() -> Self {
        Self {
            tolerance: 1.0e-6,
            detailed_analysis: true,
            rank_method: RankAnalysisMethod::QR,
            svd_max_iterations: 100,
        }
    }
}

impl ConstraintSystemDetector {
    pub fn new(tolerance: f32) -> Self {
        Self {
            tolerance,
            ..Self::default()
        }
    }
    pub fn with_method(mut self, method: RankAnalysisMethod) -> Self {
        self.rank_method = method;
        self
    }
    pub fn with_svd_method(self) -> Self {
        self.with_method(RankAnalysisMethod::SVD)
    }
    pub fn with_qr_method(self) -> Self {
        self.with_method(RankAnalysisMethod::QR)
    }

    /// 分析约束秩、冗余行和剩余自由度，保留原返回签名。
    ///
    /// # Panics
    /// 非法输入、预算未收敛或谱不能以f32表达时明确失败；需要可恢复错误时
    /// 使用[`Self::try_analyze`]。失败不再伪造零秩或完整冗余集合。
    pub fn analyze(
        &self,
        constraints: &[Constraint],
        bodies: &[RigidBodyState],
    ) -> ConstraintSystemAnalysis {
        self.try_analyze(constraints, bodies)
            .expect("约束秩分析失败；请使用try_analyze处理错误")
    }

    /// 可恢复的秩诊断入口，保留公共分解错误，不把未收敛候选当最终结果。
    ///
    /// 有限数值也可能因预算不足或输出范围拒绝，这与有效零秩系统不同。
    /// 本入口不扩展现有Jacobian语义支持范围。
    ///
    /// # 错误
    /// 逆质量、位置、诊断用接触/关节锚点或几何数值非有限时返回NonFiniteInput；
    /// 已提供刚体索引越界返回DimensionMismatch；负逆质量/非法配置返回InvalidOptions。
    /// 这些检查先于空系统和零自由度返回，不把坏输入当静态体或缺列跳过。
    /// 不验证未参与现有秩映射的完整惯性、速度、关节运动学或自定义约束实现。
    pub fn try_analyze(
        &self,
        constraints: &[Constraint],
        bodies: &[RigidBodyState],
    ) -> Result<ConstraintSystemAnalysis, LinearAlgebraError> {
        if !self.tolerance.is_finite()
            || self.tolerance <= 0.0
            || self.tolerance >= 1.0
            || (self.rank_method == RankAnalysisMethod::SVD && self.svd_max_iterations == 0)
        {
            return Err(LinearAlgebraError::InvalidOptions);
        }
        input::validate(constraints, bodies)?;
        let total_dof = active_dof_count(bodies);
        if constraints.is_empty() {
            return Ok(match self.rank_method {
                RankAnalysisMethod::QR => {
                    ConstraintSystemAnalysis::new(0, 0, total_dof, Vec::new(), Vec::new())
                }
                RankAnalysisMethod::SVD => ConstraintSystemAnalysis::with_svd(
                    0,
                    0,
                    total_dof,
                    Vec::new(),
                    Vec::new(),
                    Vec::new(),
                    0.0,
                ),
            });
        }
        if total_dof == 0 {
            let redundant = if self.detailed_analysis {
                (0..constraints.len()).collect::<Vec<_>>()
            } else {
                Vec::new()
            };
            return Ok(match self.rank_method {
                RankAnalysisMethod::QR => {
                    ConstraintSystemAnalysis::new(0, constraints.len(), 0, redundant, Vec::new())
                }
                RankAnalysisMethod::SVD => ConstraintSystemAnalysis::with_svd(
                    0,
                    constraints.len(),
                    0,
                    redundant,
                    Vec::new(),
                    Vec::new(),
                    f32::INFINITY,
                ),
            });
        }
        let jacobian = build_full_jacobian(constraints, bodies);
        Ok(match self.rank_method {
            RankAnalysisMethod::QR => {
                let (rank, permutation) = qr_rank_with_row_pivoting(&jacobian, self.tolerance)?;
                let (redundant, independent) = if self.detailed_analysis {
                    partition_row_permutation(&permutation, rank)?
                } else {
                    (Vec::new(), Vec::new())
                };
                ConstraintSystemAnalysis::new(
                    rank,
                    constraints.len(),
                    total_dof,
                    redundant,
                    independent,
                )
            }
            RankAnalysisMethod::SVD => {
                let decomposition =
                    compute_svd(&jacobian, self.tolerance, self.svd_max_iterations)?;
                let rank = decomposition.rank(self.tolerance);
                let (redundant, independent) = self.partition(&jacobian, rank)?;
                let condition = decomposition.condition_number();
                ConstraintSystemAnalysis::with_svd(
                    rank,
                    constraints.len(),
                    total_dof,
                    redundant,
                    independent,
                    decomposition.singular_values,
                    condition,
                )
            }
        })
    }

    fn partition(
        &self,
        jacobian: &rcmg_linalg::DenseMatrix,
        rank: usize,
    ) -> Result<(Vec<usize>, Vec<usize>), LinearAlgebraError> {
        if self.detailed_analysis {
            partition_constraint_rows(jacobian, rank, self.tolerance)
        } else {
            Ok((Vec::new(), Vec::new()))
        }
    }

    pub fn is_overconstrained(
        &self,
        constraints: &[Constraint],
        bodies: &[RigidBodyState],
    ) -> bool {
        self.analyze(constraints, bodies).is_overconstrained
    }
    pub fn is_underconstrained(
        &self,
        constraints: &[Constraint],
        bodies: &[RigidBodyState],
    ) -> bool {
        self.analyze(constraints, bodies).is_underconstrained
    }
    pub fn get_redundant_constraints(
        &self,
        constraints: &[Constraint],
        bodies: &[RigidBodyState],
    ) -> Vec<usize> {
        self.analyze(constraints, bodies).redundant_constraints
    }
    pub fn get_remaining_dof(
        &self,
        constraints: &[Constraint],
        bodies: &[RigidBodyState],
    ) -> usize {
        self.analyze(constraints, bodies).remaining_dof
    }
}
