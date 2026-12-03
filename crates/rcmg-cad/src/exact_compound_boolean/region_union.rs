//! 同侧不相交实体集合的一次性区域联合。

mod transaction_plan;

extern crate alloc;

use alloc::{string::String, vec, vec::Vec};
use rcmg_topo::BRepTopology;

use crate::{
    AnalyticFacePreparationCache, ExactAnalyticBooleanPipelineOptions, ExactBooleanOperation,
    exact_analytic_boolean_pipeline::execute_analytic_region_boolean_with_cache,
    exact_brep_boolean::{ExactBrepFaceSource, expanded_sources},
    exact_brep_merge::append_brep,
};

use super::{SolidPart, split_result};

struct CompoundOperand {
    topology: BRepTopology,
    face_sources: Vec<Vec<ExactBrepFaceSource>>,
}

/// 对两个已分别规范化为互不相交分量的区域执行自适应事务联合。
pub(super) fn union_disjoint_part_sets(
    mut targets: Vec<SolidPart>,
    tools: Vec<SolidPart>,
    options: ExactAnalyticBooleanPipelineOptions,
) -> Result<Vec<SolidPart>, String> {
    if targets.is_empty() {
        return Ok(tools);
    }
    if tools.is_empty() {
        return Ok(targets);
    }
    let mut cache = AnalyticFacePreparationCache::default();
    for (transaction_index, batch) in transaction_plan::plan_tool_batches(tools)
        .into_iter()
        .enumerate()
    {
        targets = union_region_transaction_adaptive(targets, batch, options, &mut cache)
            .map_err(|error| {
                alloc::format!("实体区域联合事务 {transaction_index} 失败: {error}")
            })?;
    }
    Ok(targets)
}

/// 批事务失败时保持目标原子性并二分工具集合，直至找到稳定解析粒度。
fn union_region_transaction_adaptive(
    targets: Vec<SolidPart>,
    mut tools: Vec<SolidPart>,
    options: ExactAnalyticBooleanPipelineOptions,
    cache: &mut AnalyticFacePreparationCache,
) -> Result<Vec<SolidPart>, String> {
    match union_region_transaction(targets.clone(), tools.clone(), options, cache) {
        Ok(result) => Ok(result),
        Err(_) if tools.len() > 1 => {
            let right = tools.split_off(tools.len().div_ceil(2));
            let targets = union_region_transaction_adaptive(targets, tools, options, cache)
                .map_err(|nested| alloc::format!("左侧回退失败: {nested}"))?;
            union_region_transaction_adaptive(targets, right, options, cache)
                .map_err(|nested| alloc::format!("右侧回退失败: {nested}"))
        }
        Err(error) => Err(error),
    }
}

/// 执行一个有容量上界的区域联合事务，保持所有批次共用同一解析管线。
fn union_region_transaction(
    targets: Vec<SolidPart>,
    tools: Vec<SolidPart>,
    options: ExactAnalyticBooleanPipelineOptions,
    cache: &mut AnalyticFacePreparationCache,
) -> Result<Vec<SolidPart>, String> {
    if targets.is_empty() {
        return Ok(tools);
    }
    if tools.is_empty() {
        return Ok(targets);
    }
    let target = compose_operand(targets)?;
    let tool = compose_operand(tools)?;
    let execution = execute_analytic_region_boolean_with_cache(
        &target.topology,
        &tool.topology,
        ExactBooleanOperation::Union,
        options,
        cache,
    )
    .map_err(|error| alloc::format!("实体区域解析联合失败: {error}"))?;
    let pipeline = execution.pipeline;
    let target_origins = expanded_sources(
        target.topology.faces.len(),
        &pipeline.target_materialization,
    );
    let tool_origins = expanded_sources(
        tool.topology.faces.len(),
        &pipeline.tool_materialization,
    );
    let mut sources = vec![Vec::new(); pipeline.topology.faces.len()];
    for (from, to) in &pipeline.face_map {
        let inherited = if from.0 < target_origins.len() {
            target
                .face_sources
                .get(target_origins[from.0].0)
        } else {
            let local = from.0 - target_origins.len();
            tool_origins
                .get(local)
                .and_then(|origin| tool.face_sources.get(origin.0))
        }
        .ok_or_else(|| String::from("实体区域面来源映射越界"))?;
        for source in inherited {
            if !sources[to.0].contains(source) {
                sources[to.0].push(*source);
            }
        }
    }
    split_result(&pipeline.topology, &sources)
}

fn compose_operand(parts: Vec<SolidPart>) -> Result<CompoundOperand, String> {
    let mut topology = BRepTopology::new();
    let mut face_sources = Vec::new();
    for part in parts {
        if part.topology.faces.len() != part.face_sources.len() {
            return Err(String::from("区域分量拓扑与面来源数量不一致"));
        }
        append_brep(&mut topology, &part.topology);
        face_sources.extend(part.face_sources);
    }
    topology
        .validate()
        .map_err(|error| alloc::format!("区域操作数拓扑无效: {error:?}"))?;
    Ok(CompoundOperand {
        topology,
        face_sources,
    })
}
