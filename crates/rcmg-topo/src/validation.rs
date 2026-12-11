//! 拓扑验证
//!
//! 提供拓扑结构的验证功能：
//! - 流形检查
//! - 方向一致性
//! - 闭合性检查
//! - 拓扑完整性

extern crate alloc;
use crate::BRepOperationError as BoundaryError;
use crate::brep::incidence::{BoundaryIncidence, charge};
use crate::brep::{BRep, EdgeIndex, FaceIndex};
use crate::shell::Shell;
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
    ///
    /// 空选择按集合谓词通过；不因此将空对象认证为可测度的Shell或Solid。
    pub fn is_manifold(&self, shell: &Shell) -> Result<(), ValidationError> {
        let mut used = 0;
        let mut work = |n| charge(&mut used, n);
        BoundaryIncidence::collect_with_work(self.brep, &shell.faces, &mut work)
            .and_then(|boundary| boundary.check_manifold(&mut work))
            .map_err(boundary_error)
    }

    /// 检查 Shell 的方向一致性
    ///
    /// 相邻面原环在共享边上的use必须反向，包含孔环。
    /// 仅判断局部绕序一致性，不认证实体外向、空间嵌入或壳的内外关系。
    pub fn check_orientation(&self, shell: &Shell) -> Result<(), ValidationError> {
        let mut used = 0;
        let mut work = |n| charge(&mut used, n);
        BoundaryIncidence::collect_with_work(self.brep, &shell.faces, &mut work)
            .and_then(|boundary| boundary.check_orientation(&mut work))
            .map_err(boundary_error)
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
        if shell.faces.is_empty() {
            return Err(ValidationError::Boundary(BoundaryError::InvalidBoundary));
        }
        let boundary = shell
            .boundary_edges(self.brep)
            .map_err(ValidationError::Boundary)?;

        if !boundary.is_empty() {
            return Err(ValidationError::NotClosed(boundary));
        }

        Ok(())
    }

    /// 验证原关联、顶点link、局部绕序和闭合声明，最多3200万累计逻辑工作项。
    /// 不证明无自交、曲面几何有效性或实体外向；未通过时不返回部分成功。
    pub fn validate_shell(&self, shell: &Shell) -> Result<(), ValidationError> {
        if shell.faces.is_empty() {
            return Err(ValidationError::Boundary(BoundaryError::InvalidBoundary));
        }
        let mut used = 0;
        let mut work = |n| charge(&mut used, n);
        let boundary = BoundaryIncidence::collect_with_work(self.brep, &shell.faces, &mut work)
            .map_err(boundary_error)?;
        boundary.check_manifold(&mut work).map_err(boundary_error)?;
        boundary
            .check_orientation(&mut work)
            .map_err(boundary_error)?;
        if shell.is_closed && !boundary.is_closed() {
            return Err(ValidationError::NotClosed(
                boundary.boundary_edges().collect(),
            ));
        }

        Ok(())
    }
}

fn boundary_error(error: BoundaryError) -> ValidationError {
    match error {
        BoundaryError::FaceNotFound(_)
        | BoundaryError::EdgeNotFound(_)
        | BoundaryError::VertexNotFound(_) => ValidationError::InvalidReference,
        BoundaryError::InvalidLoop(face) => ValidationError::OpenLoop(face),
        BoundaryError::NonManifoldEdge(edge) => ValidationError::NonManifoldEdge(edge),
        BoundaryError::NonManifoldVertex(vertex) => ValidationError::NonManifoldVertex(vertex),
        BoundaryError::InconsistentOrientation(edge) => {
            ValidationError::InconsistentOrientation(edge)
        }
        error => ValidationError::Boundary(error),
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

    /// 仅给出非流形边/边界孔的现有建议；不执行修复，也不是完备诊断报告。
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
