//! 解析区域联合的确定性空间分批计划。

extern crate alloc;

use alloc::vec::Vec;
use core::cmp::Ordering;

use super::super::SolidPart;

/// 单事务的组件上限用于约束交线图节点和边的组合增长。
/// 高接触阵列的候选面配对近似二次增长，8 个分量是当前解析管线的稳定上界。
const MAX_COMPONENTS_PER_TRANSACTION: usize = 8;
/// 单事务的工具面上限用于约束候选面配对和后续分类工作量。
const MAX_FACES_PER_TRANSACTION: usize = 240;
/// 中等规模区域一次求解更快，超过该规模才启用容量切分。
const DIRECT_TRANSACTION_COMPONENT_LIMIT: usize = MAX_COMPONENTS_PER_TRANSACTION;

struct LocatedPart {
    part: SolidPart,
    center: [f32; 3],
}

/// 按空间邻近性组织事务，并用拓扑工作量预算切分批次。
pub(super) fn plan_tool_batches(parts: Vec<SolidPart>) -> Vec<Vec<SolidPart>> {
    if parts.len() <= DIRECT_TRANSACTION_COMPONENT_LIMIT {
        return if parts.is_empty() {
            Vec::new()
        } else {
            alloc::vec![parts]
        };
    }
    let mut located = parts
        .into_iter()
        .map(|part| LocatedPart {
            center: part_center(&part),
            part,
        })
        .collect::<Vec<_>>();
    let axis_order = descending_extent_axes(&located);
    located.sort_by(|left, right| compare_centers(left, right, axis_order));

    let mut batches = Vec::new();
    let mut batch = Vec::new();
    let mut face_count = 0_usize;
    for located_part in located {
        let part_faces = located_part.part.topology.faces.len();
        let exceeds_component_budget = batch.len() >= MAX_COMPONENTS_PER_TRANSACTION;
        let exceeds_face_budget = !batch.is_empty()
            && face_count.saturating_add(part_faces) > MAX_FACES_PER_TRANSACTION;
        if exceeds_component_budget || exceeds_face_budget {
            batches.push(core::mem::take(&mut batch));
            face_count = 0;
        }
        face_count = face_count.saturating_add(part_faces);
        batch.push(located_part.part);
    }
    if !batch.is_empty() {
        batches.push(batch);
    }
    batches
}

fn part_center(part: &SolidPart) -> [f32; 3] {
    if part.topology.vertices.is_empty() {
        return [0.0; 3];
    }
    let mut minimum = [f32::INFINITY; 3];
    let mut maximum = [f32::NEG_INFINITY; 3];
    for vertex in &part.topology.vertices {
        let values = [vertex.point.x, vertex.point.y, vertex.point.z];
        for axis in 0..3 {
            minimum[axis] = minimum[axis].min(values[axis]);
            maximum[axis] = maximum[axis].max(values[axis]);
        }
    }
    core::array::from_fn(|axis| (minimum[axis] + maximum[axis]) * 0.5)
}

fn descending_extent_axes(parts: &[LocatedPart]) -> [usize; 3] {
    let mut minimum = [f32::INFINITY; 3];
    let mut maximum = [f32::NEG_INFINITY; 3];
    for part in parts {
        for axis in 0..3 {
            minimum[axis] = minimum[axis].min(part.center[axis]);
            maximum[axis] = maximum[axis].max(part.center[axis]);
        }
    }
    let mut axes = [0, 1, 2];
    axes.sort_by(|left, right| {
        let left_extent = maximum[*left] - minimum[*left];
        let right_extent = maximum[*right] - minimum[*right];
        right_extent
            .total_cmp(&left_extent)
            .then_with(|| left.cmp(right))
    });
    axes
}

fn compare_centers(left: &LocatedPart, right: &LocatedPart, axes: [usize; 3]) -> Ordering {
    for axis in axes {
        let ordering = left.center[axis].total_cmp(&right.center[axis]);
        if ordering != Ordering::Equal {
            return ordering;
        }
    }
    Ordering::Equal
}

#[cfg(test)]
mod tests {
    use super::{MAX_COMPONENTS_PER_TRANSACTION, MAX_FACES_PER_TRANSACTION};

    #[test]
    fn transaction_limits_are_independent_and_bounded() {
        const {
            assert!(MAX_COMPONENTS_PER_TRANSACTION > 1);
            assert!(MAX_FACES_PER_TRANSACTION >= MAX_COMPONENTS_PER_TRANSACTION);
        }
    }
}
