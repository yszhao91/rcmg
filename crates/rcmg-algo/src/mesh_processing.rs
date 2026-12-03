//! 网格处理算法
//!
//! 提供网格简化、平滑、修复等算法。

#![allow(clippy::assign_op_pattern)]

extern crate alloc;
use alloc::{vec, vec::Vec};

use rcmg_core::XYZ;
use rcmg_spatial::AABB;

/// 网格顶点
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshVertex {
    /// 顶点位置
    pub position: XYZ<f32>,
    /// 顶点法线
    pub normal: XYZ<f32>,
}

/// 网格三角形
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshTriangle {
    /// 三角形顶点索引
    pub indices: [usize; 3],
}

/// 网格数据结构
#[derive(Debug, Clone)]
pub struct Mesh {
    /// 顶点列表
    pub vertices: Vec<MeshVertex>,
    /// 三角形列表
    pub triangles: Vec<MeshTriangle>,
}

impl Mesh {
    /// 创建空网格
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            triangles: Vec::new(),
        }
    }

    /// 添加顶点
    pub fn add_vertex(&mut self, position: XYZ<f32>, normal: XYZ<f32>) -> usize {
        let index = self.vertices.len();
        self.vertices.push(MeshVertex { position, normal });
        index
    }

    /// 添加三角形
    pub fn add_triangle(&mut self, v0: usize, v1: usize, v2: usize) -> Option<usize> {
        if v0 >= self.vertices.len() || v1 >= self.vertices.len() || v2 >= self.vertices.len() {
            return None;
        }
        let index = self.triangles.len();
        self.triangles.push(MeshTriangle {
            indices: [v0, v1, v2],
        });
        Some(index)
    }

    /// 计算包围盒
    pub fn bounding_box(&self) -> Option<AABB> {
        if self.vertices.is_empty() {
            return None;
        }

        let first = self.vertices[0].position;
        let mut min = first;
        let mut max = first;

        for vertex in &self.vertices {
            let p = vertex.position;
            min.x = min.x.min(p.x);
            min.y = min.y.min(p.y);
            min.z = min.z.min(p.z);
            max.x = max.x.max(p.x);
            max.y = max.y.max(p.y);
            max.z = max.z.max(p.z);
        }

        Some(AABB::from_min_max(min, max))
    }

    /// 计算三角形法线
    pub fn triangle_normal(&self, triangle_index: usize) -> Option<XYZ<f32>> {
        if triangle_index >= self.triangles.len() {
            return None;
        }

        let tri = &self.triangles[triangle_index];
        let v0 = self.vertices[tri.indices[0]].position;
        let v1 = self.vertices[tri.indices[1]].position;
        let v2 = self.vertices[tri.indices[2]].position;

        let edge1 = v1 - v0;
        let edge2 = v2 - v0;
        let normal = edge1.cross(edge2);

        let length = (normal.x * normal.x + normal.y * normal.y + normal.z * normal.z).sqrt();
        if length < 1e-6 {
            return None;
        }

        Some(XYZ::new(
            normal.x / length,
            normal.y / length,
            normal.z / length,
        ))
    }

    /// 重新计算所有顶点法线（基于相邻三角形的平均）
    pub fn recalculate_normals(&mut self) {
        // 初始化所有法线为零
        for vertex in &mut self.vertices {
            vertex.normal = XYZ::new(0.0, 0.0, 0.0);
        }

        // 累加每个三角形的法线到其顶点
        for i in 0..self.triangles.len() {
            if let Some(normal) = self.triangle_normal(i) {
                let tri = &self.triangles[i];
                for &idx in &tri.indices {
                    let v = &mut self.vertices[idx];
                    v.normal = v.normal + normal;
                }
            }
        }

        // 归一化所有顶点法线
        for vertex in &mut self.vertices {
            let n = vertex.normal;
            let length = (n.x * n.x + n.y * n.y + n.z * n.z).sqrt();
            if length > 1e-6 {
                vertex.normal = XYZ::new(n.x / length, n.y / length, n.z / length);
            }
        }
    }

    /// 移除退化三角形（面积接近零的三角形）
    pub fn remove_degenerate_triangles(&mut self, threshold: f32) -> usize {
        let mut removed = 0;
        let mut i = 0;

        while i < self.triangles.len() {
            let tri = &self.triangles[i];
            let v0 = self.vertices[tri.indices[0]].position;
            let v1 = self.vertices[tri.indices[1]].position;
            let v2 = self.vertices[tri.indices[2]].position;

            let edge1 = v1 - v0;
            let edge2 = v2 - v0;
            let cross = edge1.cross(edge2);
            let area = (cross.x * cross.x + cross.y * cross.y + cross.z * cross.z).sqrt() * 0.5;

            if area < threshold {
                self.triangles.remove(i);
                removed += 1;
                continue;
            }
            i += 1;
        }

        removed
    }

    /// 移除孤立顶点（不被任何三角形引用的顶点）
    pub fn remove_isolated_vertices(&mut self) -> usize {
        let mut used = vec![false; self.vertices.len()];

        // 标记所有被使用的顶点
        for tri in &self.triangles {
            for &idx in &tri.indices {
                used[idx] = true;
            }
        }

        // 创建旧索引到新索引的映射
        let mut old_to_new = vec![0; self.vertices.len()];
        let mut new_index = 0;
        for (i, &is_used) in used.iter().enumerate() {
            if is_used {
                old_to_new[i] = new_index;
                new_index += 1;
            }
        }

        // 移除未使用的顶点
        let removed = self.vertices.len() - new_index;
        self.vertices.retain(|_| {
            let keep = used[0];
            used.remove(0);
            keep
        });

        // 更新三角形索引
        for tri in &mut self.triangles {
            for idx in &mut tri.indices {
                *idx = old_to_new[*idx];
            }
        }

        removed
    }
}

impl Default for Mesh {
    fn default() -> Self {
        Self::new()
    }
}

mod smoothing;
#[cfg(test)]
mod tests;
