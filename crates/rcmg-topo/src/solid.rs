//! Solid 拓扑结构
//!
//! Solid 是闭合 Shell 的集合，表示一个实体。

extern crate alloc;
use crate::brep::BRep;
use crate::shell::{Shell, ShellIndex};
use alloc::{collections::BTreeSet, vec, vec::Vec};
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

    /// 验证派生关联、闭合及互异壳身份；不证明空间嵌入或空腔包含关系。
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

        let mut seen = BTreeSet::from([self.outer_shell]);
        // 原壳身份不能作为自己的空腔，也不能重复相减。
        for &shell_idx in &self.inner_shells {
            if !seen.insert(shell_idx) {
                return false;
            }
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

    /// 对已满足合法嵌套/无自交前置条件的派生闭壳计算质量属性。
    /// 检查原关联和连通定向，指定内壳反向；不认证空间嵌入或自动修复相交壳。
    pub fn mass_properties(
        &self,
        shells: &[Shell],
        brep: &BRep,
    ) -> Result<rcmg_mesh::measurement::BoundaryMassProperties, crate::BRepOperationError> {
        crate::derived_measurement::mass(self, shells, brep)
    }
    /// 体积L³（Xor为m³）；闭合声明不是闭合证书，坏输入明确拒绝。
    pub fn volume(&self, shells: &[Shell], brep: &BRep) -> Result<f64, crate::BRepOperationError> {
        Ok(self.mass_properties(shells, brep)?.volume)
    }
    /// 合法实体边界面积L²（Xor为m²），含空腔表面。
    pub fn surface_area(
        &self,
        shells: &[Shell],
        brep: &BRep,
    ) -> Result<f64, crate::BRepOperationError> {
        Ok(self.mass_properties(shells, brep)?.surface_area)
    }
    /// 体积质心m，包含空腔的有符号贡献。
    pub fn centroid(
        &self,
        shells: &[Shell],
        brep: &BRep,
    ) -> Result<XYZ<f64>, crate::BRepOperationError> {
        Ok(self.mass_properties(shells, brep)?.centroid)
    }
}
#[cfg(test)]
mod tests;
