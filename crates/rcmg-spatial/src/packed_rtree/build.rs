use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_geometry::AABB;

use super::node::PackedRTreeNode;

pub(super) fn hierarchy<I: Ord>(
    entries: &mut [(I, AABB)],
    max_children: usize,
) -> (Vec<PackedRTreeNode>, Option<usize>) {
    if entries.is_empty() {
        return (Vec::new(), None);
    }
    let world = entries
        .iter()
        .fold(AABB::EMPTY, |bounds, (_, entry)| bounds.union(entry));
    entries.sort_by(|(left_id, left), (right_id, right)| {
        morton(left.center(), &world)
            .cmp(&morton(right.center(), &world))
            .then_with(|| left_id.cmp(right_id))
    });
    let mut nodes = Vec::new();
    let mut level = Vec::new();
    for start in (0..entries.len()).step_by(max_children) {
        let end = (start + max_children).min(entries.len());
        let bounds = entries[start..end]
            .iter()
            .fold(AABB::EMPTY, |bounds, (_, entry)| bounds.union(entry));
        level.push(nodes.len());
        nodes.push(PackedRTreeNode::Leaf {
            bounds,
            entries: start..end,
        });
    }
    while level.len() > 1 {
        let mut parent_level = Vec::new();
        for start in (0..level.len()).step_by(max_children) {
            let end = (start + max_children).min(level.len());
            let children = level[start..end].to_vec();
            let bounds = children.iter().fold(AABB::EMPTY, |bounds, child| {
                bounds.union(nodes[*child].bounds())
            });
            parent_level.push(nodes.len());
            nodes.push(PackedRTreeNode::Branch { bounds, children });
        }
        level = parent_level;
    }
    (nodes, level.first().copied())
}

fn morton(point: XYZ<f32>, world: &AABB) -> u32 {
    let size = world.size();
    let x = quantize(point.x, world.min.x, size.x);
    let y = quantize(point.y, world.min.y, size.y);
    let z = quantize(point.z, world.min.z, size.z);
    spread(x) | (spread(y) << 1) | (spread(z) << 2)
}

fn quantize(value: f32, minimum: f32, extent: f32) -> u32 {
    if extent <= f32::EPSILON {
        0
    } else {
        (((value - minimum) / extent).clamp(0.0, 1.0) * 1023.0) as u32
    }
}

fn spread(mut value: u32) -> u32 {
    value &= 0x0000_03ff;
    value = (value | value << 16) & 0x0300_00ff;
    value = (value | value << 8) & 0x0300_f00f;
    value = (value | value << 4) & 0x030c_30c3;
    (value | value << 2) & 0x0924_9249
}
