//! 有序工具体的事务式单实体精确布尔序列。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;

use rcmg_topo::BRepTopology;

use crate::{
    AnalyticFacePreparationCache, AnalyticFacePreparationStats, ExactAnalyticBooleanExecution,
    ExactAnalyticBooleanPipelineError, ExactAnalyticBooleanPipelineOptions, ExactBooleanOperation,
    execute_analytic_boolean_with_cache,
};

/// 有序布尔序列失败。
#[derive(Debug, Clone, PartialEq)]
pub enum ExactBooleanSequenceError {
    /// 未提供工具实体。
    EmptyTools,
    /// 目标实体无效。
    InvalidTargetSolid,
    #[doc = "指定步骤的工具实体无效。"]
    InvalidToolSolid {
        #[doc = "发生错误或产生结果的步骤索引。"]
        step: usize,
    },
    /// 指定布尔步骤执行失败。
    Step {
        /// 发生错误或产生结果的步骤索引。
        step: usize,
        /// 底层操作返回的具体错误。
        error: ExactAnalyticBooleanPipelineError,
    },
    #[doc = "指定步骤产生了非预期实体数量。"]
    ResultSolidCount {
        #[doc = "发生错误或产生结果的步骤索引。"]
        step: usize,
        #[doc = "该类别的元素数量。"]
        count: usize,
    },
}

impl fmt::Display for ExactBooleanSequenceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTools => formatter.write_str("精确布尔序列没有工具体"),
            Self::InvalidTargetSolid => formatter.write_str("精确布尔序列目标实体无效"),
            Self::InvalidToolSolid { step } => {
                write!(formatter, "精确布尔序列步骤 {step} 的工具体无效")
            }
            Self::Step { step, error } => {
                write!(formatter, "精确布尔序列步骤 {step} 失败: {error}")
            }
            Self::ResultSolidCount { step, count } => write!(
                formatter,
                "精确布尔序列步骤 {step} 产生 {count} 个实体，违反单实体合同"
            ),
        }
    }
}

/// 有序布尔序列的最终拓扑和每一步完整执行记录。
#[derive(Debug, Clone)]
pub struct ExactBooleanSequenceResult {
    /// 操作完成后的 B-Rep 拓扑。
    pub topology: BRepTopology,
    /// 各步骤的执行记录。
    pub steps: Vec<ExactAnalyticBooleanExecution>,
    /// 整个序列共享的参数域准备缓存统计。
    pub preparation: AnalyticFacePreparationStats,
}

/// 依次将多个工具体应用到一个目标实体。
///
/// 任一步失败都只返回错误，不修改输入；每一步结果必须保持单实体，适用于孔、槽、
/// 局部切除和由多个重叠凸刀具体组成的特征。
pub fn execute_single_solid_boolean_sequence(
    target: &BRepTopology,
    target_solid_index: usize,
    tools: &[BRepTopology],
    operation: ExactBooleanOperation,
    options: ExactAnalyticBooleanPipelineOptions,
) -> Result<ExactBooleanSequenceResult, ExactBooleanSequenceError> {
    if tools.is_empty() {
        return Err(ExactBooleanSequenceError::EmptyTools);
    }
    if target.solids.get(target_solid_index).is_none() {
        return Err(ExactBooleanSequenceError::InvalidTargetSolid);
    }
    let mut current = target.clone();
    let mut current_solid_index = target_solid_index;
    let mut steps = Vec::with_capacity(tools.len());
    let mut preparation_cache = AnalyticFacePreparationCache::default();
    for (step, tool) in tools.iter().enumerate() {
        if tool.solids.len() != 1 {
            return Err(ExactBooleanSequenceError::InvalidToolSolid { step });
        }
        let execution = execute_analytic_boolean_with_cache(
            &current,
            current_solid_index,
            tool,
            0,
            operation,
            options,
            &mut preparation_cache,
        )
        .map_err(|error| ExactBooleanSequenceError::Step { step, error })?;
        let next = execution.pipeline.topology.clone();
        if next.solids.len() != 1 {
            return Err(ExactBooleanSequenceError::ResultSolidCount {
                step,
                count: next.solids.len(),
            });
        }
        current = next;
        current_solid_index = 0;
        steps.push(execution);
    }
    Ok(ExactBooleanSequenceResult {
        topology: current,
        steps,
        preparation: preparation_cache.stats(),
    })
}
