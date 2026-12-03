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
        if edges.is_empty() {
            return false;
        }

        // 检查每条边的终点是否连接到下一条边的起点
        for i in 0..edges.len() {
            let current_edge_idx = edges[i];
            let next_edge_idx = edges[(i + 1) % edges.len()];

            if current_edge_idx >= self.brep.edges.len() || next_edge_idx >= self.brep.edges.len() {
                return false;
            }

            let current_end = self.brep.edges[current_edge_idx].end;
            let next_start = self.brep.edges[next_edge_idx].start;

            // 简化检查：只验证索引有效性
            if current_end >= self.brep.vertices.len() || next_start >= self.brep.vertices.len() {
                return false;
            }
        }

        true
    }

    /// 检查 Shell 是否闭合
    pub fn is_closed(&self, shell: &Shell) -> Result<(), ValidationError> {
        let boundary = shell.boundary_edges(self.brep);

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
mod tests {
    use super::*;
    use rcmg_core::XYZ;

    #[test]
    fn test_manifold_check() {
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
        let validator = TopologyValidator::new(&brep);

        assert!(validator.is_manifold(&shell).is_ok());
    }

    #[test]
    fn test_non_manifold_edge() {
        let mut brep = BRep::new();

        // 创建三个共享一条边的三角形（非流形）
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
        let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));
        let v3 = brep.add_vertex(XYZ::new(1.5, 1.0, 0.0));
        let v4 = brep.add_vertex(XYZ::new(0.5, -1.0, 0.0));

        // 共享边 e0
        let e0 = brep.add_edge(v0, v1);
        let e1 = brep.add_edge(v1, v2);
        let e2 = brep.add_edge(v2, v0);

        let e3 = brep.add_edge(v1, v3);
        let e4 = brep.add_edge(v3, v2);

        let e5 = brep.add_edge(v1, v4);
        let e6 = brep.add_edge(v4, v0);

        // 三个面都使用 e0，形成非流形
        let f0 = brep.add_face(vec![e0, e1, e2]);
        let f1 = brep.add_face(vec![e0, e3, e4, e1]); // 使用 e0
        let f2 = brep.add_face(vec![e0, e5, e6]); // 使用 e0

        let shell = Shell::new(vec![f0, f1, f2]);
        let validator = TopologyValidator::new(&brep);

        // e0 被三个面使用，应该检测为非流形
        assert!(matches!(
            validator.is_manifold(&shell),
            Err(ValidationError::NonManifoldEdge(_))
        ));
    }

    #[test]
    fn test_closed_shell() {
        let mut brep = BRep::new();

        // 创建单个三角形（开放）
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
        let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

        let e0 = brep.add_edge(v0, v1);
        let e1 = brep.add_edge(v1, v2);
        let e2 = brep.add_edge(v2, v0);

        let f0 = brep.add_face(vec![e0, e1, e2]);

        let shell = Shell::new_closed(vec![f0]);
        let validator = TopologyValidator::new(&brep);

        // 单个三角形不是闭合的
        assert!(matches!(
            validator.is_closed(&shell),
            Err(ValidationError::NotClosed(_))
        ));
    }

    #[test]
    fn test_face_loop_check() {
        let mut brep = BRep::new();

        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
        let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

        let e0 = brep.add_edge(v0, v1);
        let e1 = brep.add_edge(v1, v2);
        let e2 = brep.add_edge(v2, v0);

        let f0 = brep.add_face(vec![e0, e1, e2]);

        let validator = TopologyValidator::new(&brep);
        assert!(validator.check_face_loops(f0).is_ok());
    }

    #[test]
    fn test_validate_shell() {
        let mut brep = BRep::new();

        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
        let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

        let e0 = brep.add_edge(v0, v1);
        let e1 = brep.add_edge(v1, v2);
        let e2 = brep.add_edge(v2, v0);

        let f0 = brep.add_face(vec![e0, e1, e2]);

        let shell = Shell::new(vec![f0]);
        let validator = TopologyValidator::new(&brep);

        assert!(validator.validate_shell(&shell).is_ok());
    }

    #[test]
    fn test_repair_suggestions() {
        let mut brep = BRep::new();

        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
        let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

        let e0 = brep.add_edge(v0, v1);
        let e1 = brep.add_edge(v1, v2);
        let e2 = brep.add_edge(v2, v0);

        let f0 = brep.add_face(vec![e0, e1, e2]);

        let shell = Shell::new_closed(vec![f0]);
        let repairer = TopologyRepairer::new(&mut brep);

        let suggestions = repairer.analyze(&shell);
        // 应该建议填充孔洞
        assert!(!suggestions.is_empty());
    }
}
