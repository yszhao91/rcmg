//! Solid 拓扑结构
//!
//! Solid 是闭合 Shell 的集合，表示一个实体。

extern crate alloc;
use crate::brep::BRep;
use crate::shell::{Shell, ShellIndex};
use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;

/// Solid 索引
pub type SolidIndex = usize;

/// Solid（实体）
///
/// Solid 由一个外壳和零个或多个内壳（空腔）组成。
/// 所有 Shell 必须是闭合的。
#[derive(Debug, Clone)]
pub struct Solid {
    /// 外壳索引
    pub outer_shell: ShellIndex,
    /// 内壳索引列表（空腔）
    pub inner_shells: Vec<ShellIndex>,
}

impl Solid {
    /// 创建新 Solid
    pub fn new(outer_shell: ShellIndex) -> Self {
        Self {
            outer_shell,
            inner_shells: Vec::new(),
        }
    }

    /// 添加内壳（空腔）
    pub fn add_cavity(&mut self, shell: ShellIndex) {
        self.inner_shells.push(shell);
    }

    /// 获取所有 Shell
    pub fn all_shells(&self) -> Vec<ShellIndex> {
        let mut shells = vec![self.outer_shell];
        shells.extend(&self.inner_shells);
        shells
    }

    /// 验证 Solid 的拓扑一致性
    pub fn validate(&self, shells: &[Shell], brep: &BRep) -> bool {
        // 检查外壳索引有效
        if self.outer_shell >= shells.len() {
            return false;
        }

        // 检查外壳是否闭合
        if !shells[self.outer_shell].is_closed {
            return false;
        }

        // 验证外壳
        if !shells[self.outer_shell].validate(brep) {
            return false;
        }

        // 检查所有内壳
        for &shell_idx in &self.inner_shells {
            if shell_idx >= shells.len() {
                return false;
            }

            // 内壳必须闭合
            if !shells[shell_idx].is_closed {
                return false;
            }

            // 验证内壳
            if !shells[shell_idx].validate(brep) {
                return false;
            }
        }

        true
    }

    /// 计算 Solid 的体积（近似，使用散度定理）
    pub fn volume(&self, shells: &[Shell], brep: &BRep) -> Result<f32, crate::BRepOperationError> {
        let mut volume = 0.0;

        // 外壳贡献正体积
        let shell = shells
            .get(self.outer_shell)
            .ok_or(crate::BRepOperationError::ShellNotFound(self.outer_shell))?;
        volume += shell_signed_volume(shell, brep)?;

        // 内壳贡献负体积
        for &shell_idx in &self.inner_shells {
            let shell = shells
                .get(shell_idx)
                .ok_or(crate::BRepOperationError::ShellNotFound(shell_idx))?;
            volume -= shell_signed_volume(shell, brep)?;
        }

        Ok(volume.abs())
    }

    /// 计算 Solid 的表面积
    pub fn surface_area(
        &self,
        shells: &[Shell],
        brep: &BRep,
    ) -> Result<f32, crate::BRepOperationError> {
        let mut area = 0.0;

        // 外壳表面积
        let shell = shells
            .get(self.outer_shell)
            .ok_or(crate::BRepOperationError::ShellNotFound(self.outer_shell))?;
        area += shell.area(brep)?;

        // 内壳表面积
        for &shell_idx in &self.inner_shells {
            let shell = shells
                .get(shell_idx)
                .ok_or(crate::BRepOperationError::ShellNotFound(shell_idx))?;
            area += shell.area(brep)?;
        }

        Ok(area)
    }

    /// 计算 Solid 的质心（近似）
    pub fn centroid(&self, shells: &[Shell], brep: &BRep) -> XYZ<f32> {
        if self.outer_shell < shells.len() {
            shells[self.outer_shell].centroid(brep)
        } else {
            XYZ::new(0.0, 0.0, 0.0)
        }
    }
}

/// 计算 Shell 的有向体积（使用散度定理）
fn shell_signed_volume(shell: &Shell, brep: &BRep) -> Result<f32, crate::BRepOperationError> {
    let mut volume = 0.0;

    for &face_idx in &shell.faces {
        let face = brep
            .faces
            .get(face_idx)
            .ok_or(crate::BRepOperationError::FaceNotFound(face_idx))?;
        let vertices: Vec<XYZ<f32>> = brep
            .boundary_vertices(&face.outer_loop)?
            .into_iter()
            .map(|id| brep.vertices[id].position)
            .collect();

        if vertices.len() < 3 {
            return Err(crate::BRepOperationError::InvalidBoundary);
        }

        // 使用扇形三角剖分计算体积贡献
        let v0 = vertices[0];

        for i in 1..vertices.len() - 1 {
            let v1 = vertices[i];
            let v2 = vertices[i + 1];

            // 四面体体积 = (1/6) * dot(v0, cross(v1, v2))
            let cross = v1.cross(v2);
            volume += v0.dot(cross) / 6.0;
        }
    }

    Ok(volume)
}

#[cfg(test)]
mod tests;
