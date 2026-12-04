//! 同一精确Boolean计算与审计，按消费者的分区所有权显式选择结果规整政策。
use super::*;

/// 按原生几何能力执行精确布尔，聚合结果中的严格同向共面分片，再完整审计。
/// 无网格回退，原操作数只读；结果保native边界、孔环和完整面来源集合。
pub fn execute_brep_boolean(
    target: &BRepTopology,
    tool: &BRepTopology,
    operation: ExactBooleanOperation,
    options: ExactAnalyticBooleanPipelineOptions,
) -> Result<ExactBrepBooleanResult, ExactBrepBooleanError> {
    super::execute(target, tool, operation, options, true)
}

/// 保留计算结果的共面分区，用于另有作者边/材质/历史保护政策的消费者。
/// 与默认入口共用全部计算、压实、谱系及实体审计；只不执行自动共面聚面。
/// 受保护作者可随后显式调用Topo聚面事务，授权自己的分隔边集合。
pub fn execute_brep_boolean_preserving_partitions(
    target: &BRepTopology,
    tool: &BRepTopology,
    operation: ExactBooleanOperation,
    options: ExactAnalyticBooleanPipelineOptions,
) -> Result<ExactBrepBooleanResult, ExactBrepBooleanError> {
    super::execute(target, tool, operation, options, false)
}
