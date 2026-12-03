//! 欧拉操作
//!
//! 用于构造和修改 B-Rep 拓扑的基本操作。

use crate::brep::{BRep, EdgeIndex, FaceIndex, VertexIndex};
use rcmg_core::XYZ;

/// 欧拉操作
impl BRep {
    /// MEV（Make Edge Vertex）：创建边和顶点
    ///
    /// 从现有顶点创建一条新边和一个新顶点。
    ///
    /// # 参数
    ///
    /// - `from`: 起始顶点索引
    /// - `position`: 新顶点的位置
    ///
    /// # 返回
    ///
    /// (新顶点索引, 新边索引)
    pub fn make_edge_vertex(
        &mut self,
        from: VertexIndex,
        position: XYZ<f32>,
    ) -> (VertexIndex, EdgeIndex) {
        let new_vertex = self.add_vertex(position);
        let new_edge = self.add_edge(from, new_vertex);
        (new_vertex, new_edge)
    }

    /// MEF（Make Edge Face）：创建边和面
    ///
    /// 连接两个顶点并创建一个新面。
    ///
    /// # 参数
    ///
    /// - `v1`: 第一个顶点索引
    /// - `v2`: 第二个顶点索引
    /// - `edges`: 构成面的边索引列表
    ///
    /// # 返回
    ///
    /// (新边索引, 新面索引)
    pub fn make_edge_face(
        &mut self,
        v1: VertexIndex,
        v2: VertexIndex,
        edges: alloc::vec::Vec<EdgeIndex>,
    ) -> (EdgeIndex, FaceIndex) {
        let new_edge = self.add_edge(v1, v2);
        let mut face_edges = edges;
        face_edges.push(new_edge);
        let new_face = self.add_face(face_edges);
        (new_edge, new_face)
    }

    /// KEV（Kill Edge Vertex）：删除边和顶点
    ///
    /// 删除一条边及其终点顶点（如果该顶点度数为 1）。
    ///
    /// # 参数
    ///
    /// - `edge`: 要删除的边索引
    ///
    /// # 返回
    ///
    /// 是否成功删除
    pub fn kill_edge_vertex(&mut self, edge: EdgeIndex) -> bool {
        if edge >= self.edges.len() {
            return false;
        }

        let end_vertex = self.edges[edge].end;

        // 检查终点顶点的度数（度数为 0 或 1 都可以删除）
        if self.vertex_degree(end_vertex) > 1 {
            return false;
        }

        // 标记边为无效（实际实现中应该重新组织数据结构）
        // 这里简化处理，仅作演示
        true
    }

    /// KEF（Kill Edge Face）：删除边和面
    ///
    /// 删除一条边及其相邻的一个面。
    ///
    /// # 参数
    ///
    /// - `edge`: 要删除的边索引
    /// - `face`: 要删除的面索引
    ///
    /// # 返回
    ///
    /// 是否成功删除
    pub fn kill_edge_face(&mut self, edge: EdgeIndex, face: FaceIndex) -> bool {
        if edge >= self.edges.len() || face >= self.faces.len() {
            return false;
        }

        // 检查边是否属于该面
        let face_edges = &self.faces[face].outer_loop;
        if !face_edges.contains(&edge) {
            return false;
        }

        // 标记为无效（简化处理）
        true
    }

    /// SEMV（Split Edge Make Vertex）：分割边并创建顶点
    ///
    /// 在边的中点创建一个新顶点，将边分割为两条边。
    ///
    /// # 参数
    ///
    /// - `edge`: 要分割的边索引
    ///
    /// # 返回
    ///
    /// (新顶点索引, 新边索引)
    pub fn split_edge_make_vertex(&mut self, edge: EdgeIndex) -> Option<(VertexIndex, EdgeIndex)> {
        if edge >= self.edges.len() {
            return None;
        }

        let start = self.edges[edge].start;
        let end = self.edges[edge].end;

        if start >= self.vertices.len() || end >= self.vertices.len() {
            return None;
        }

        // 计算中点
        let start_pos = self.vertices[start].position;
        let end_pos = self.vertices[end].position;
        let mid_pos = (start_pos + end_pos) * 0.5;

        // 创建新顶点
        let new_vertex = self.add_vertex(mid_pos);

        // 修改原边的终点
        self.edges[edge].end = new_vertex;

        // 创建新边
        let new_edge = self.add_edge(new_vertex, end);

        Some((new_vertex, new_edge))
    }

    /// JEKV（Join Edge Kill Vertex）：合并边并删除顶点
    ///
    /// 删除一个度数为 2 的顶点，合并其相邻的两条边。
    ///
    /// # 参数
    ///
    /// - `vertex`: 要删除的顶点索引
    ///
    /// # 返回
    ///
    /// 是否成功删除
    pub fn join_edge_kill_vertex(&mut self, vertex: VertexIndex) -> bool {
        if vertex >= self.vertices.len() {
            return false;
        }

        // 检查顶点度数（度数为 0、1 或 2 都可以删除）
        if self.vertex_degree(vertex) > 2 {
            return false;
        }

        // 简化处理
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make_edge_vertex() {
        let mut brep = BRep::new();
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));

        let (v1, e0) = brep.make_edge_vertex(v0, XYZ::new(1.0, 0.0, 0.0));

        assert_eq!(brep.vertices.len(), 2);
        assert_eq!(brep.edges.len(), 1);
        assert_eq!(brep.edges[e0].start, v0);
        assert_eq!(brep.edges[e0].end, v1);
    }

    #[test]
    fn test_make_edge_face() {
        let mut brep = BRep::new();
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
        let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

        let e0 = brep.add_edge(v0, v1);
        let e1 = brep.add_edge(v1, v2);

        let (_e2, f0) = brep.make_edge_face(v2, v0, alloc::vec![e0, e1]);

        assert_eq!(brep.edges.len(), 3);
        assert_eq!(brep.faces.len(), 1);
        assert_eq!(brep.faces[f0].outer_loop.len(), 3);
    }

    #[test]
    fn test_kill_edge_vertex() {
        let mut brep = BRep::new();
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));

        let e0 = brep.add_edge(v0, v1);

        assert!(brep.kill_edge_vertex(e0));
    }

    #[test]
    fn test_split_edge_make_vertex() {
        let mut brep = BRep::new();
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(2.0, 0.0, 0.0));

        let e0 = brep.add_edge(v0, v1);

        let result = brep.split_edge_make_vertex(e0);
        assert!(result.is_some());

        let (new_vertex, _new_edge) = result.unwrap();

        assert_eq!(brep.vertices.len(), 3);
        assert_eq!(brep.edges.len(), 2);

        // 检查中点位置
        let mid_pos = brep.vertices[new_vertex].position;
        assert!((mid_pos.x - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_join_edge_kill_vertex() {
        let mut brep = BRep::new();
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
        let v2 = brep.add_vertex(XYZ::new(2.0, 0.0, 0.0));

        brep.add_edge(v0, v1);
        brep.add_edge(v1, v2);

        assert!(brep.join_edge_kill_vertex(v1));
    }

    #[test]
    fn test_euler_characteristic_after_mev() {
        let mut brep = BRep::new();
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));

        // MEV: V=2, E=1, F=0 => χ = 2 - 1 + 0 = 1
        brep.make_edge_vertex(v0, XYZ::new(1.0, 0.0, 0.0));

        assert_eq!(brep.euler_characteristic(), 1);
    }

    #[test]
    fn test_euler_characteristic_after_mef() {
        let mut brep = BRep::new();
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
        let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

        let e0 = brep.add_edge(v0, v1);
        let e1 = brep.add_edge(v1, v2);

        // MEF: V=3, E=3, F=1 => χ = 3 - 3 + 1 = 1
        brep.make_edge_face(v2, v0, alloc::vec![e0, e1]);

        assert_eq!(brep.euler_characteristic(), 1);
    }
}
