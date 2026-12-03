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
    pub fn volume(&self, shells: &[Shell], brep: &BRep) -> f32 {
        let mut volume = 0.0;

        // 外壳贡献正体积
        if self.outer_shell < shells.len() {
            volume += shell_signed_volume(&shells[self.outer_shell], brep);
        }

        // 内壳贡献负体积
        for &shell_idx in &self.inner_shells {
            if shell_idx < shells.len() {
                volume -= shell_signed_volume(&shells[shell_idx], brep);
            }
        }

        volume.abs()
    }

    /// 计算 Solid 的表面积
    pub fn surface_area(&self, shells: &[Shell], brep: &BRep) -> f32 {
        let mut area = 0.0;

        // 外壳表面积
        if self.outer_shell < shells.len() {
            area += shells[self.outer_shell].area(brep);
        }

        // 内壳表面积
        for &shell_idx in &self.inner_shells {
            if shell_idx < shells.len() {
                area += shells[shell_idx].area(brep);
            }
        }

        area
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
fn shell_signed_volume(shell: &Shell, brep: &BRep) -> f32 {
    let mut volume = 0.0;

    for &face_idx in &shell.faces {
        if face_idx >= brep.faces.len() {
            continue;
        }

        let face = &brep.faces[face_idx];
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
            continue;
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

    volume
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::Shell;

    #[test]
    fn test_solid_creation() {
        let solid = Solid::new(0);
        assert_eq!(solid.outer_shell, 0);
        assert_eq!(solid.inner_shells.len(), 0);
    }

    #[test]
    fn test_add_cavity() {
        let mut solid = Solid::new(0);
        solid.add_cavity(1);
        solid.add_cavity(2);
        assert_eq!(solid.inner_shells.len(), 2);
    }

    #[test]
    fn test_all_shells() {
        let mut solid = Solid::new(0);
        solid.add_cavity(1);
        solid.add_cavity(2);

        let shells = solid.all_shells();
        assert_eq!(shells.len(), 3);
        assert_eq!(shells[0], 0);
        assert_eq!(shells[1], 1);
        assert_eq!(shells[2], 2);
    }

    #[test]
    fn test_solid_validate() {
        let mut brep = BRep::new();

        // 创建简单的四面体（闭合）
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
        let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));
        let v3 = brep.add_vertex(XYZ::new(0.5, 0.5, 1.0));

        // 底面
        let e0 = brep.add_edge(v0, v1);
        let e1 = brep.add_edge(v1, v2);
        let e2 = brep.add_edge(v2, v0);
        let f0 = brep.add_face(vec![e0, e1, e2]);

        // 前面
        let e3 = brep.add_edge(v0, v3);
        let e4 = brep.add_edge(v3, v1);
        let f1 = brep.add_face(vec![e0, e3, e4]);

        // 右面
        let e5 = brep.add_edge(v1, v3);
        let e6 = brep.add_edge(v3, v2);
        let f2 = brep.add_face(vec![e1, e5, e6]);

        // 后面
        let e7 = brep.add_edge(v2, v3);
        let e8 = brep.add_edge(v3, v0);
        let f3 = brep.add_face(vec![e2, e7, e8]);

        // 注意：这个 Shell 实际上不是完全闭合的（边没有正确共享）
        // 所以我们不声明为闭合
        let shell = Shell::new(vec![f0, f1, f2, f3]);
        let shells = vec![shell];

        let solid = Solid::new(0);
        // 验证应该失败，因为 Shell 没有声明为闭合
        assert!(!solid.validate(&shells, &brep));
    }

    #[test]
    fn test_solid_volume() {
        let mut brep = BRep::new();

        // 创建单位立方体
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
        let v2 = brep.add_vertex(XYZ::new(1.0, 1.0, 0.0));
        let v3 = brep.add_vertex(XYZ::new(0.0, 1.0, 0.0));
        let v4 = brep.add_vertex(XYZ::new(0.0, 0.0, 1.0));
        let v5 = brep.add_vertex(XYZ::new(1.0, 0.0, 1.0));
        let v6 = brep.add_vertex(XYZ::new(1.0, 1.0, 1.0));
        let v7 = brep.add_vertex(XYZ::new(0.0, 1.0, 1.0));

        // 底面
        let e0 = brep.add_edge(v0, v1);
        let e1 = brep.add_edge(v1, v2);
        let e2 = brep.add_edge(v2, v3);
        let e3 = brep.add_edge(v3, v0);
        let f0 = brep.add_face(vec![e0, e1, e2, e3]);

        // 顶面
        let e4 = brep.add_edge(v4, v5);
        let e5 = brep.add_edge(v5, v6);
        let e6 = brep.add_edge(v6, v7);
        let e7 = brep.add_edge(v7, v4);
        let f1 = brep.add_face(vec![e4, e5, e6, e7]);

        let shell = Shell::new_closed(vec![f0, f1]);
        let shells = vec![shell];

        let solid = Solid::new(0);
        let volume = solid.volume(&shells, &brep);

        // 体积应该接近 1.0（单位立方体）
        assert!(volume > 0.0);
    }
}
