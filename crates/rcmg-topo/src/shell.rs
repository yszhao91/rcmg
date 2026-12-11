//! Shell 拓扑结构
//!
//! Shell 是面的集合，可以是开放的或闭合的。

extern crate alloc;
use crate::brep::incidence::{BoundaryIncidence, charge};
use crate::brep::{BRep, EdgeIndex, FaceIndex};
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

    /// 原边ID的开放边，包含外环和孔环；坏引用明确报错。
    pub fn boundary_edges(&self, brep: &BRep) -> Result<Vec<EdgeIndex>, crate::BRepOperationError> {
        Ok(BoundaryIncidence::collect(brep, &self.faces)?
            .boundary_edges()
            .collect())
    }
    /// 检查派生关联及闭合声明；不认证空间无自交或空腔包含关系。
    pub fn validate(&self, brep: &BRep) -> bool {
        if self.faces.is_empty() {
            return false;
        }
        let mut used = 0;
        let mut work = |n| charge(&mut used, n);
        BoundaryIncidence::collect_with_work(brep, &self.faces, &mut work).is_ok_and(|boundary| {
            (!self.is_closed || boundary.is_closed()) && boundary.check_manifold(&mut work).is_ok()
        })
    }
    /// 共用Mesh面积属性，含凹域/孔洞；便捷入口默认最多3200万高层工作项。
    pub fn measure(
        &self,
        brep: &BRep,
    ) -> Result<rcmg_mesh::measurement::SurfaceProperties, crate::BRepOperationError> {
        crate::derived_measurement::surface(self, brep)
    }
    /// 表面积，单位L²；派生f32输入以f64累加，Xor的L为m。
    pub fn area(&self, brep: &BRep) -> Result<f64, crate::BRepOperationError> {
        Ok(self.measure(brep)?.area)
    }
    /// 面积加权质心，单位m；空/非法输入不返回原点。
    pub fn centroid(&self, brep: &BRep) -> Result<XYZ<f64>, crate::BRepOperationError> {
        Ok(self.measure(brep)?.centroid)
    }
}
#[cfg(test)]
mod tests;
