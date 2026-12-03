//! 多实体并集的确定性平衡归并计划。

extern crate alloc;

use alloc::{format, string::String, vec::Vec};

use crate::{
    AnalyticFacePreparationCache, ExactAnalyticBooleanPipelineOptions, ExactBooleanOperation,
};

use super::{SolidPart, pair_boolean};

/// 以平衡树归并实体，避免单一目标拓扑在长序列中线性膨胀。
pub(super) fn union_parts(
    parts: Vec<SolidPart>,
    options: ExactAnalyticBooleanPipelineOptions,
) -> Result<Vec<SolidPart>, String> {
    let mut cache = AnalyticFacePreparationCache::default();
    let mut pair_index = 0_usize;
    union_balanced(parts, options, &mut cache, &mut pair_index)
}

fn union_balanced(
    mut parts: Vec<SolidPart>,
    options: ExactAnalyticBooleanPipelineOptions,
    cache: &mut AnalyticFacePreparationCache,
    pair_index: &mut usize,
) -> Result<Vec<SolidPart>, String> {
    if parts.len() <= 1 {
        return Ok(parts);
    }
    let right = parts.split_off(parts.len().div_ceil(2));
    let left = union_balanced(parts, options, cache, pair_index)?;
    let right = union_balanced(right, options, cache, pair_index)?;
    merge_part_sets(left, right, options, cache, pair_index)
}

fn merge_part_sets(
    mut result: Vec<SolidPart>,
    incoming: Vec<SolidPart>,
    options: ExactAnalyticBooleanPipelineOptions,
    cache: &mut AnalyticFacePreparationCache,
    pair_index: &mut usize,
) -> Result<Vec<SolidPart>, String> {
    for mut current in incoming {
        let mut index = 0;
        while index < result.len() {
            if !aabbs_overlap(&result[index], &current, options.geometric_tolerance) {
                index += 1;
                continue;
            }
            trace_pair_start(*pair_index, &result[index], &current);
            let started = trace_started();
            let merged = pair_boolean(
                &result[index],
                &current,
                ExactBooleanOperation::Union,
                options,
                cache,
            )?;
            trace_pair_end(*pair_index, started, merged.len());
            *pair_index += 1;
            match merged.len() {
                1 => {
                    result.swap_remove(index);
                    current = merged.into_iter().next().expect("长度已验证");
                    index = 0;
                }
                2 => index += 1,
                count => return Err(format!("两个实体的并集产生了 {count} 个分量")),
            }
        }
        result.push(current);
    }
    Ok(result)
}

fn aabbs_overlap(first: &SolidPart, second: &SolidPart, tolerance: f32) -> bool {
    let Some(first_bounds) = part_bounds(first) else {
        return true;
    };
    let Some(second_bounds) = part_bounds(second) else {
        return true;
    };
    (0..3).all(|axis| {
        first_bounds.0[axis] <= second_bounds.1[axis] + tolerance
            && second_bounds.0[axis] <= first_bounds.1[axis] + tolerance
    })
}

fn part_bounds(part: &SolidPart) -> Option<([f32; 3], [f32; 3])> {
    let first = part.topology.vertices.first()?.point;
    let mut minimum = [first.x, first.y, first.z];
    let mut maximum = minimum;
    for vertex in &part.topology.vertices[1..] {
        let values = [vertex.point.x, vertex.point.y, vertex.point.z];
        for axis in 0..3 {
            minimum[axis] = minimum[axis].min(values[axis]);
            maximum[axis] = maximum[axis].max(values[axis]);
        }
    }
    Some((minimum, maximum))
}

#[cfg(feature = "std")]
fn trace_started() -> Option<std::time::Instant> {
    crate::exact_boolean_trace::timing_enabled().then(std::time::Instant::now)
}

#[cfg(not(feature = "std"))]
fn trace_started() {}

#[cfg(feature = "std")]
fn trace_pair_start(index: usize, target: &SolidPart, tool: &SolidPart) {
    if crate::exact_boolean_trace::timing_enabled() {
        eprintln!(
            "RCMG compound pair {index} start: target_faces={}, tool_faces={}",
            target.topology.faces.len(),
            tool.topology.faces.len()
        );
    }
}

#[cfg(not(feature = "std"))]
fn trace_pair_start(_index: usize, _target: &SolidPart, _tool: &SolidPart) {}

#[cfg(feature = "std")]
fn trace_pair_end(
    index: usize,
    started: Option<std::time::Instant>,
    result_solid_count: usize,
) {
    if let Some(started) = started {
        eprintln!(
            "RCMG compound pair {index} end: elapsed={:?}, result_solids={result_solid_count}",
            started.elapsed()
        );
    }
}

#[cfg(not(feature = "std"))]
fn trace_pair_end(_index: usize, _started: (), _result_solid_count: usize) {}
