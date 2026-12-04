//! 严格同向平面之间的分片边分类，复用Geometry唯一精确平面支撑核。
use super::{
    BRepTopology, EdgeOrientation, FaceOrientation, SurfaceGeometry, edge_uses::edge_uses,
};
use alloc::{vec, vec::Vec};
use rcmg_geometry::plane_frame_relation::same_oriented_plane_support_f32;

impl BRepTopology {
    /// 分类两个不同同向Plane面之间的内部共面分片边，槽位与原edges一一对应。
    ///
    /// 仅供已验证、不可变同版BRep的冷显示分类；不删除边、不合面、不改变身份。
    /// 恰有两个有效反向使用且严格同向同支撑时为true；边界、线网、非流形、
    /// 非Plane、近共面及无证输入均保留为false，不能按角度容差隐藏真实微小折边。
    /// 显式作者分割是否显示由消费者策略决定，不能把本结果当删除/融合许可。
    /// 单次索引遍历，不逐边重扫全部面；结果应与拓扑同寿命缓存。
    pub fn planar_partition_edges(&self) -> Vec<bool> {
        let mut result = vec![false; self.edges.len()];
        let Some(uses) = edge_uses(self) else {
            return result;
        };
        for (index, pair) in uses.iter().enumerate() {
            let (Some(a), Some(b)) = (pair.first, pair.second) else {
                continue;
            };
            if pair.extra || a.face == b.face {
                continue;
            }
            let (Some(first), Some(second)) = (self.faces.get(a.face.0), self.faces.get(b.face.0))
            else {
                continue;
            };
            let (SurfaceGeometry::Plane(p), SurfaceGeometry::Plane(q)) =
                (&first.surface, &second.surface)
            else {
                continue;
            };
            let reverse_a = first.orientation == FaceOrientation::Reversed;
            let reverse_b = second.orientation == FaceOrientation::Reversed;
            let forward_a = (a.orientation == EdgeOrientation::Forward) != reverse_a;
            let forward_b = (b.orientation == EdgeOrientation::Forward) != reverse_b;
            if forward_a == forward_b {
                continue;
            }
            let frame_a = [
                p.origin,
                if reverse_a { -p.u_axis } else { p.u_axis },
                p.v_axis,
            ];
            let frame_b = [
                q.origin,
                if reverse_b { -q.u_axis } else { q.u_axis },
                q.v_axis,
            ];
            result[index] = same_oriented_plane_support_f32(frame_a, frame_b) == Ok(true);
        }
        result
    }
}

#[cfg(test)]
mod tests;
