//! 三角网格的边使用查询；不代表完整流形或自相交认证。
use super::{Edge, TopologyMesh};
use alloc::vec::Vec;

impl TopologyMesh {
    /// 获取所有边
    pub fn get_edges(&self) -> Vec<Edge> {
        let mut edges = Vec::new();

        for face in &self.faces {
            for edge in face.edges().iter() {
                if !edges.contains(edge) {
                    edges.push(*edge);
                }
            }
        }

        edges
    }

    /// 查找边界边（只被一个面使用的边）
    pub fn find_boundary_edges(&self) -> Vec<Edge> {
        let mut edge_count = alloc::collections::BTreeMap::new();

        for face in &self.faces {
            for edge in face.edges().iter() {
                *edge_count.entry(*edge).or_insert(0) += 1;
            }
        }

        edge_count
            .into_iter()
            .filter(|(_, count)| *count == 1)
            .map(|(edge, _)| edge)
            .collect()
    }

    /// 查找非流形边（被超过两个面使用的边）
    pub fn find_non_manifold_edges(&self) -> Vec<Edge> {
        let mut edge_count = alloc::collections::BTreeMap::new();

        for face in &self.faces {
            for edge in face.edges().iter() {
                *edge_count.entry(*edge).or_insert(0) += 1;
            }
        }

        edge_count
            .into_iter()
            .filter(|(_, count)| *count > 2)
            .map(|(edge, _)| edge)
            .collect()
    }
}
