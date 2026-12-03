//! 解析曲面复合体的实体集合分解、布尔折叠与来源重组。

mod region_union;
mod union_plan;

extern crate alloc;

use alloc::{format, string::String, vec, vec::Vec};
use rcmg_topo::BRepTopology;

use crate::{
    AnalyticFacePreparationCache, BooleanOperandSide, ExactAnalyticBooleanPipelineOptions,
    ExactBooleanOperation,
    exact_analytic_boolean_pipeline::execute_analytic_boolean_with_cache,
    exact_brep_boolean::{
        ExactBrepBooleanResult, ExactBrepBooleanStrategy, ExactBrepFaceSource, expanded_sources,
    },
    exact_brep_merge::append_brep,
    exact_solid_extract::extract_brep_solid,
};

#[derive(Clone)]
struct SolidPart {
    topology: BRepTopology,
    face_sources: Vec<Vec<ExactBrepFaceSource>>,
}

/// 对任意有效实体集合执行布尔，不把复合体结构泄漏给单实体解析管线。
pub(crate) fn execute_compound_analytic_boolean(
    target: &BRepTopology,
    tool: &BRepTopology,
    operation: ExactBooleanOperation,
    options: ExactAnalyticBooleanPipelineOptions,
) -> Result<ExactBrepBooleanResult, String> {
    let target_parts = operand_parts(target, BooleanOperandSide::Target)?;
    let tool_parts = operand_parts(tool, BooleanOperandSide::Tool)?;
    let parts = match operation {
        ExactBooleanOperation::Union => {
            let targets = union_plan::union_parts(target_parts, options)?;
            // 阵列工具常由大量仅接触目标主体、彼此只共边的实体组成。先做工具-工具
            // 联合会制造无意义的切触布尔和窄面；区域事务应直接把空间批次并入目标。
            region_union::union_disjoint_part_sets(targets, tool_parts, options)?
        }
        ExactBooleanOperation::Difference => difference_parts(target_parts, &tool_parts, options)?,
        ExactBooleanOperation::Intersection => {
            intersection_parts(&target_parts, &tool_parts, options)?
        }
        ExactBooleanOperation::SymmetricDifference => {
            let mut values = difference_parts(target_parts.clone(), &tool_parts, options)?;
            values.extend(difference_parts(tool_parts, &target_parts, options)?);
            union_plan::union_parts(values, options)?
        }
    };
    compose_result(parts)
}

fn operand_parts(
    topology: &BRepTopology,
    operand: BooleanOperandSide,
) -> Result<Vec<SolidPart>, String> {
    (0..topology.solids.len())
        .map(|index| {
            let extracted = extract_brep_solid(topology, index)
                .ok_or_else(|| format!("无法提取实体分量 {index}"))?;
            let face_sources = extracted
                .source_faces
                .iter()
                .map(|face| {
                    vec![ExactBrepFaceSource {
                        operand,
                        face: *face,
                    }]
                })
                .collect();
            Ok(SolidPart {
                topology: extracted.topology,
                face_sources,
            })
        })
        .collect()
}

fn difference_parts(
    mut targets: Vec<SolidPart>,
    tools: &[SolidPart],
    options: ExactAnalyticBooleanPipelineOptions,
) -> Result<Vec<SolidPart>, String> {
    let mut preparation_cache = AnalyticFacePreparationCache::default();
    for tool in tools {
        let mut next = Vec::new();
        for target in targets {
            next.extend(pair_boolean(
                &target,
                tool,
                ExactBooleanOperation::Difference,
                options,
                &mut preparation_cache,
            )?);
        }
        targets = next;
        if targets.is_empty() {
            break;
        }
    }
    Ok(targets)
}

fn intersection_parts(
    targets: &[SolidPart],
    tools: &[SolidPart],
    options: ExactAnalyticBooleanPipelineOptions,
) -> Result<Vec<SolidPart>, String> {
    let mut intersections = Vec::new();
    let mut preparation_cache = AnalyticFacePreparationCache::default();
    for target in targets {
        for tool in tools {
            intersections.extend(pair_boolean(
                target,
                tool,
                ExactBooleanOperation::Intersection,
                options,
                &mut preparation_cache,
            )?);
        }
    }
    union_plan::union_parts(intersections, options)
}

fn pair_boolean(
    target: &SolidPart,
    tool: &SolidPart,
    operation: ExactBooleanOperation,
    options: ExactAnalyticBooleanPipelineOptions,
    preparation_cache: &mut AnalyticFacePreparationCache,
) -> Result<Vec<SolidPart>, String> {
    let execution = execute_analytic_boolean_with_cache(
        &target.topology,
        0,
        &tool.topology,
        0,
        operation,
        options,
        preparation_cache,
    )
    .map_err(|error| format!("实体分量解析布尔失败: {error}"))?;
    let pipeline = execution.pipeline;
    let target_origins = expanded_sources(
        target.topology.faces.len(),
        &pipeline.target_materialization,
    );
    let tool_origins = expanded_sources(tool.topology.faces.len(), &pipeline.tool_materialization);
    let mut sources = vec![Vec::new(); pipeline.topology.faces.len()];
    for (from, to) in &pipeline.face_map {
        let inherited = if from.0 < target_origins.len() {
            target.face_sources.get(target_origins[from.0].0)
        } else {
            let local = from.0 - target_origins.len();
            tool_origins
                .get(local)
                .and_then(|origin| tool.face_sources.get(origin.0))
        }
        .ok_or_else(|| String::from("实体分量面来源映射越界"))?;
        for source in inherited {
            if !sources[to.0].contains(source) {
                sources[to.0].push(*source);
            }
        }
    }
    split_result(&pipeline.topology, &sources)
}

fn split_result(
    topology: &BRepTopology,
    sources: &[Vec<ExactBrepFaceSource>],
) -> Result<Vec<SolidPart>, String> {
    (0..topology.solids.len())
        .map(|index| {
            let extracted = extract_brep_solid(topology, index)
                .ok_or_else(|| format!("无法压紧结果实体分量 {index}"))?;
            let face_sources = extracted
                .source_faces
                .iter()
                .map(|face| {
                    sources
                        .get(face.0)
                        .filter(|items| !items.is_empty())
                        .cloned()
                        .ok_or_else(|| String::from("结果面缺少输入来源"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(SolidPart {
                topology: extracted.topology,
                face_sources,
            })
        })
        .collect()
}

fn compose_result(parts: Vec<SolidPart>) -> Result<ExactBrepBooleanResult, String> {
    let mut topology = BRepTopology::new();
    let mut face_sources = Vec::new();
    for part in parts {
        if part.topology.faces.len() != part.face_sources.len() {
            return Err(String::from("实体分量拓扑与面来源数量不一致"));
        }
        append_brep(&mut topology, &part.topology);
        face_sources.extend(part.face_sources);
    }
    topology
        .validate()
        .map_err(|error| format!("复合体结果拓扑无效: {error:?}"))?;
    Ok(ExactBrepBooleanResult {
        topology,
        face_sources,
        retained: crate::exact_brep_boolean::ExactBrepBooleanRetained::default(),
        strategy: ExactBrepBooleanStrategy::Analytic,
        audit: None,
    })
}
