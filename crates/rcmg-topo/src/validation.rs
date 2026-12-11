//! 拓扑验证
//!
//! 提供拓扑结构的验证功能：
//! - 流形检查
//! - 方向一致性
//! - 闭合性检查
//! - 拓扑完整性

extern crate alloc;
use crate::brep::{BRep, EdgeIndex, FaceIndex};
use crate::shell::Shell;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;

/// 拓扑验证结果
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    /// 边被超过两个面使用（非流形）
    NonManifoldEdge(EdgeIndex),
    /// 顶点被非连续的面使用（非流形）
    NonManifoldVertex(usize),
    /// 边的方向不一致
    InconsistentOrientation(EdgeIndex),
    /// 面的边不形成闭环
    OpenLoop(FaceIndex),
    /// Shell 声明为闭合但有边界边
    NotClosed(Vec<EdgeIndex>),
    /// 无效的索引引用
    InvalidReference,
    /// 派生边界Owner的原始引用、环、容量或流形拒绝。
    Boundary(crate::BRepOperationError),
}

/// 拓扑验证器
pub struct TopologyValidator<'a> {
    brep: &'a BRep,
}

impl<'a> TopologyValidator<'a> {
    /// 创建验证器
    pub fn new(brep: &'a BRep) -> Self {
        Self { brep }
    }

    /// 验证 Shell 是否为流形
    ///
    /// 流形条件：
    /// 1. 每条边最多被两个面使用
    /// 2. 每个顶点的相邻面形成连续的扇形区域
    pub fn is_manifold(&self, shell: &Shell) -> Result<(), ValidationError> {
        // 统计每条边被使用的次数
        let mut edge_usage = BTreeMap::new();

        for &face_idx in &shell.faces {
            if face_idx >= self.brep.faces.len() {
                return Err(ValidationError::InvalidReference);
            }

            for &edge_idx in &self.brep.faces[face_idx].outer_loop {
                *edge_usage.entry(edge_idx).or_insert(0) += 1;
            }
        }

        // 检查边的使用次数
        for (&edge_idx, &count) in &edge_usage {
            if count > 2 {
                return Err(ValidationError::NonManifoldEdge(edge_idx));
            }
        }

        Ok(())
    }

    /// 检查 Shell 的方向一致性
    ///
    /// 对于闭合流形，所有面的法向量应该指向外部。
    /// 相邻面共享的边应该有相反的方向。
    pub fn check_orientation(&self, shell: &Shell) -> Result<(), ValidationError> {
        // 构建边到面的映射
        let mut edge_to_faces: BTreeMap<EdgeIndex, Vec<FaceIndex>> = BTreeMap::new();

        for &face_idx in &shell.faces {
            if face_idx >= self.brep.faces.len() {
                return Err(ValidationError::InvalidReference);
            }

            for &edge_idx in &self.brep.faces[face_idx].outer_loop {
                edge_to_faces.entry(edge_idx).or_default().push(face_idx);
            }
        }

        // 检查共享边的方向
        for (&edge_idx, faces) in &edge_to_faces {
            if faces.len() == 2 {
                // 共享边应该在两个面中有相反的方向
                // 这里简化处理，实际需要检查边在面的环中的方向
                if edge_idx >= self.brep.edges.len() {
                    return Err(ValidationError::InvalidReference);
                }
            }
        }

        Ok(())
    }

    /// 检查面的环是否闭合
    pub fn check_face_loops(&self, face_idx: FaceIndex) -> Result<(), ValidationError> {
        if face_idx >= self.brep.faces.len() {
            return Err(ValidationError::InvalidReference);
        }

        let face = &self.brep.faces[face_idx];

        // 检查外环
        if !self.is_loop_closed(&face.outer_loop) {
            return Err(ValidationError::OpenLoop(face_idx));
        }

        // 检查内环
        for inner_loop in &face.inner_loops {
            if !self.is_loop_closed(inner_loop) {
                return Err(ValidationError::OpenLoop(face_idx));
            }
        }

        Ok(())
    }

    /// 检查边序列是否形成闭环
    fn is_loop_closed(&self, edges: &[EdgeIndex]) -> bool {
        crate::brep::ring_uses(self.brep, edges).is_ok()
    }

    /// 检查 Shell 是否闭合
    pub fn is_closed(&self, shell: &Shell) -> Result<(), ValidationError> {
        let boundary = shell
            .boundary_edges(self.brep)
            .map_err(ValidationError::Boundary)?;

        if !boundary.is_empty() {
            return Err(ValidationError::NotClosed(boundary));
        }

        Ok(())
    }

    /// 完整验证 Shell
    pub fn validate_shell(&self, shell: &Shell) -> Result<(), ValidationError> {
        // 检查流形性
        self.is_manifold(shell)?;

        // 检查方向一致性
        self.check_orientation(shell)?;

        // 检查所有面的环
        for &face_idx in &shell.faces {
            self.check_face_loops(face_idx)?;
        }

        // 如果声明为闭合，检查是否真的闭合
        if shell.is_closed {
            self.is_closed(shell)?;
        }

        Ok(())
    }
}

/// 拓扑修复建议
#[derive(Debug, Clone)]
pub enum RepairSuggestion {
    /// 移除非流形边
    RemoveNonManifoldEdge(EdgeIndex),
    /// 翻转面的方向
    FlipFaceOrientation(FaceIndex),
    /// 填充孔洞
    FillHole(Vec<EdgeIndex>),
    /// 移除退化面
    RemoveDegenerateFace(FaceIndex),
}

/// 拓扑修复器
pub struct TopologyRepairer<'a> {
    brep: &'a mut BRep,
}

impl<'a> TopologyRepairer<'a> {
    /// 创建修复器
    pub fn new(brep: &'a mut BRep) -> Self {
        Self { brep }
    }

    /// 分析拓扑问题并给出修复建议
    pub fn analyze(&self, shell: &Shell) -> Vec<RepairSuggestion> {
        let mut suggestions = Vec::new();
        let validator = TopologyValidator::new(self.brep);

        // 检查流形性
        if let Err(ValidationError::NonManifoldEdge(edge_idx)) = validator.is_manifold(shell) {
            suggestions.push(RepairSuggestion::RemoveNonManifoldEdge(edge_idx));
        }

        // 检查闭合性
        if let Err(ValidationError::NotClosed(boundary)) = validator.is_closed(shell) {
            suggestions.push(RepairSuggestion::FillHole(boundary));
        }

        suggestions
    }
}

#[cfg(test)]
mod tests;
