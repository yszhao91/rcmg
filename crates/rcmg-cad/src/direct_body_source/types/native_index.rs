//! 同次Codec认证的原生稠密事实；不接另一Source、不做world逆投影或近平面搜索。
use super::{DirectBodyPlane, DirectBodyPlaneSupport};
use alloc::{collections::BTreeMap, vec::Vec};
use rcmg_topo::{EdgeId, ParametricCurve2D, VertexId};

/// 仅此Decoded有效的原生关联索引；旧版本为空，不能持久化稠密槽。
#[derive(Debug, Clone, Default)]
pub struct DecodedNativeParameters {
    pub(in crate::direct_body_source) planes: Vec<DirectBodyPlaneSupport>,
    pub(in crate::direct_body_source) vertices: BTreeMap<(usize, usize), [f32; 2]>,
    pub(in crate::direct_body_source) edges: BTreeMap<(usize, usize), ParametricCurve2D>,
    pub(in crate::direct_body_source) edge_planes: BTreeMap<usize, Vec<usize>>,
}
impl DecodedNativeParameters {
    /// 查完全相同native字段位的声明Plane；不同参数框或未知Frame不回退。
    pub fn plane_index(&self, plane: DirectBodyPlane) -> Option<usize> {
        self.planes
            .iter()
            .position(|p| native_plane_key(p.plane) == native_plane_key(plane))
    }
    /// 返回同次支撑槽的原native参数框。
    pub fn plane(&self, plane: usize) -> Option<DirectBodyPlane> {
        self.planes.get(plane).map(|p| p.plane)
    }
    /// 返回同次支撑槽的真实持久支撑ID。
    pub fn plane_id(&self, plane: usize) -> Option<&str> {
        self.planes.get(plane).map(|p| p.id.as_str())
    }
    /// 真实VertexID已由Codec投影为本次VertexId；UV不是重新投影的缓存。
    pub fn vertex_uv(&self, plane: usize, vertex: VertexId) -> Option<[f32; 2]> {
        self.vertices.get(&(plane, vertex.0)).copied()
    }
    /// 返回同一真实Edge的已认证原参数曲线；trim仍取本次Topo的原有向区间。
    pub fn edge_curve(&self, plane: usize, edge: EdgeId) -> Option<&ParametricCurve2D> {
        self.edges.get(&(plane, edge.0))
    }
    /// 稳定稠密顺序遍历本Plane声明的真实边，未知槽返回空序列。
    pub fn edges_on_plane(
        &self,
        plane: usize,
    ) -> impl Iterator<Item = (EdgeId, &ParametricCurve2D)> {
        self.edges
            .range((plane, 0)..=(plane, usize::MAX))
            .map(|((_, edge), curve)| (EdgeId(*edge), curve))
    }
    /// 沿同一认证索引列出真实Edge的声明Plane，避免消费者重复扫描/重建索引。
    pub fn edge_planes(&self, edge: EdgeId) -> impl Iterator<Item = usize> {
        self.edge_planes.get(&edge.0).into_iter().flatten().copied()
    }
}

/// 原native位键共用一个Owner；零符号也不被近似Frame比较改写。
pub(in crate::direct_body_source) fn native_plane_key(plane: DirectBodyPlane) -> [u32; 9] {
    let [a, b, c] = [plane.origin, plane.u_axis, plane.v_axis];
    [a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]].map(f32::to_bits)
}
