//! Shell 拓扑结构
//!
//! Shell 是面的集合，可以是开放的或闭合的。

extern crate alloc;
use crate::brep::{BRep, EdgeIndex, Face, FaceIndex};
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// Shell 索引
pub type ShellIndex = usize;

/// Shell（壳）
///
/// Shell 是面的集合，表示一个连续的曲面。
/// 可以是开放的（有边界）或闭合的（无边界）。
#[derive(Debug, Clone)]
pub struct Shell {
    /// 面索引列表
    pub faces: Vec<FaceIndex>,
    /// 是否闭合
    pub is_closed: bool,
}

impl Shell {
    /// 创建新 Shell
    pub fn new(faces: Vec<FaceIndex>) -> Self {
        Self {
            faces,
            is_closed: false,
        }
    }

    /// 创建闭合 Shell
    pub fn new_closed(faces: Vec<FaceIndex>) -> Self {
        Self {
            faces,
            is_closed: true,
        }
    }

    /// 添加面
    pub fn add_face(&mut self, face: FaceIndex) {
        self.faces.push(face);
    }

    /// 获取面数量
    pub fn face_count(&self) -> usize {
        self.faces.len()
    }

    /// 检查是否包含指定面
    pub fn contains_face(&self, face: FaceIndex) -> bool {
        self.faces.contains(&face)
    }

    /// 计算 Shell 的边界边
    pub fn boundary_edges(&self, brep: &BRep) -> Vec<EdgeIndex> {
        let mut edge_count = alloc::collections::BTreeMap::new();

        // 统计每条边被使用的次数
        for &face_idx in &self.faces {
            if face_idx < brep.faces.len() {
                for &edge_idx in &brep.faces[face_idx].outer_loop {
                    *edge_count.entry(edge_idx).or_insert(0) += 1;
                }
            }
        }

        // 边界边只被一个面使用
        edge_count
            .into_iter()
            .filter(|(_, count)| *count == 1)
            .map(|(edge, _)| edge)
            .collect()
    }

    /// 验证 Shell 的拓扑一致性
    pub fn validate(&self, brep: &BRep) -> bool {
        // 检查所有面索引有效
        for &face_idx in &self.faces {
            if face_idx >= brep.faces.len() {
                return false;
            }
        }

        // 如果声明为闭合，检查是否真的闭合
        if self.is_closed {
            let boundary = self.boundary_edges(brep);
            if !boundary.is_empty() {
                return false;
            }
        }

        true
    }

    /// 计算 Shell 的表面积（近似）
    pub fn area(&self, brep: &BRep) -> f32 {
        let mut total_area = 0.0;

        for &face_idx in &self.faces {
            if face_idx < brep.faces.len() {
                total_area += face_area(&brep.faces[face_idx], brep);
            }
        }

        total_area
    }

    /// 计算 Shell 的质心（近似）
    pub fn centroid(&self, brep: &BRep) -> XYZ<f32> {
        let mut sum = XYZ::new(0.0, 0.0, 0.0);
        let mut count = 0;

        for &face_idx in &self.faces {
            if face_idx < brep.faces.len() {
                let vertices = brep.face_vertices(face_idx);
                for &v_idx in &vertices {
                    if v_idx < brep.vertices.len() {
                        sum += brep.vertices[v_idx].position;
                        count += 1;
                    }
                }
            }
        }

        if count > 0 {
            sum * (1.0 / count as f32)
        } else {
            XYZ::new(0.0, 0.0, 0.0)
        }
    }
}

/// 计算面的面积（使用三角剖分近似）
fn face_area(face: &Face, brep: &BRep) -> f32 {
    let vertices: Vec<XYZ<f32>> = face
        .outer_loop
        .iter()
        .filter_map(|&edge_idx| {
            if edge_idx < brep.edges.len() {
                let v_idx = brep.edges[edge_idx].start;
                if v_idx < brep.vertices.len() {
                    Some(brep.vertices[v_idx].position)
                } else {
                    None
                }
            } else {
                None
            }
        })
        .collect();

    if vertices.len() < 3 {
        return 0.0;
    }

    // 使用扇形三角剖分计算面积
    let mut area = 0.0;
    let v0 = vertices[0];

    for i in 1..vertices.len() - 1 {
        let v1 = vertices[i];
        let v2 = vertices[i + 1];

        // 三角形面积 = 0.5 * |cross(v1-v0, v2-v0)|
        let edge1 = v1 - v0;
        let edge2 = v2 - v0;
        let cross = edge1.cross(edge2);
        area += cross.length() * 0.5;
    }

    area
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shell_creation() {
        let shell = Shell::new(vec![0, 1, 2]);
        assert_eq!(shell.face_count(), 3);
        assert!(!shell.is_closed);
    }

    #[test]
    fn test_closed_shell() {
        let shell = Shell::new_closed(vec![0, 1, 2, 3, 4, 5]);
        assert_eq!(shell.face_count(), 6);
        assert!(shell.is_closed);
    }

    #[test]
    fn test_add_face() {
        let mut shell = Shell::new(vec![0, 1]);
        shell.add_face(2);
        assert_eq!(shell.face_count(), 3);
    }

    #[test]
    fn test_contains_face() {
        let shell = Shell::new(vec![0, 1, 2]);
        assert!(shell.contains_face(1));
        assert!(!shell.contains_face(3));
    }

    #[test]
    fn test_boundary_edges() {
        let mut brep = BRep::new();

        // 创建两个相邻的三角形
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
        let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));
        let v3 = brep.add_vertex(XYZ::new(1.5, 1.0, 0.0));

        let e0 = brep.add_edge(v0, v1);
        let e1 = brep.add_edge(v1, v2);
        let e2 = brep.add_edge(v2, v0);

        let e3 = brep.add_edge(v1, v3);
        let e4 = brep.add_edge(v3, v2);
        // e1 是共享边

        let f0 = brep.add_face(vec![e0, e1, e2]);
        let f1 = brep.add_face(vec![e3, e4, e1]);

        let shell = Shell::new(vec![f0, f1]);
        let boundary = shell.boundary_edges(&brep);

        // 边界边应该是 e0, e2, e3, e4（不包括共享边 e1）
        assert_eq!(boundary.len(), 4);
    }

    #[test]
    fn test_shell_area() {
        let mut brep = BRep::new();

        // 创建单位正方形
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
        let v2 = brep.add_vertex(XYZ::new(1.0, 1.0, 0.0));
        let v3 = brep.add_vertex(XYZ::new(0.0, 1.0, 0.0));

        let e0 = brep.add_edge(v0, v1);
        let e1 = brep.add_edge(v1, v2);
        let e2 = brep.add_edge(v2, v3);
        let e3 = brep.add_edge(v3, v0);

        let f0 = brep.add_face(vec![e0, e1, e2, e3]);

        let shell = Shell::new(vec![f0]);
        let area = shell.area(&brep);

        // 单位正方形面积应该接近 1.0
        assert!((area - 1.0).abs() < 0.1);
    }

    #[test]
    fn test_shell_centroid() {
        let mut brep = BRep::new();

        // 创建单位正方形
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
        let v2 = brep.add_vertex(XYZ::new(1.0, 1.0, 0.0));
        let v3 = brep.add_vertex(XYZ::new(0.0, 1.0, 0.0));

        let e0 = brep.add_edge(v0, v1);
        let e1 = brep.add_edge(v1, v2);
        let e2 = brep.add_edge(v2, v3);
        let e3 = brep.add_edge(v3, v0);

        let f0 = brep.add_face(vec![e0, e1, e2, e3]);

        let shell = Shell::new(vec![f0]);
        let centroid = shell.centroid(&brep);

        // 质心应该在 (0.5, 0.5, 0.0)
        assert!((centroid.x - 0.5).abs() < 0.1);
        assert!((centroid.y - 0.5).abs() < 0.1);
        assert!(centroid.z.abs() < 0.1);
    }
}
