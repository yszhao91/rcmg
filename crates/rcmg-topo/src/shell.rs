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
    pub fn area(&self, brep: &BRep) -> Result<f32, crate::BRepOperationError> {
        let mut total_area = 0.0;

        for &face_idx in &self.faces {
            let face = brep
                .faces
                .get(face_idx)
                .ok_or(crate::BRepOperationError::FaceNotFound(face_idx))?;
            total_area += face_area(face, brep)?;
        }

        Ok(total_area)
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
fn face_area(face: &Face, brep: &BRep) -> Result<f32, crate::BRepOperationError> {
    let vertices: Vec<XYZ<f32>> = brep
        .boundary_vertices(&face.outer_loop)?
        .into_iter()
        .map(|id| brep.vertices[id].position)
        .collect();

    if vertices.len() < 3 {
        return Err(crate::BRepOperationError::InvalidBoundary);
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

    Ok(area)
}

#[cfg(test)]
mod tests;
