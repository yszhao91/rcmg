//! Compound 拓扑结构
//!
//! Compound 是拓扑元素的集合，可以包含任意类型的拓扑对象。

extern crate alloc;
use crate::brep::{BRep, EdgeIndex, FaceIndex, VertexIndex};
use crate::shell::ShellIndex;
use crate::solid::SolidIndex;
use alloc::vec::Vec;

/// Compound（复合体）
///
/// Compound 是拓扑元素的异构集合，可以包含：
/// - 顶点
/// - 边
/// - 面
/// - Shell
/// - Solid
/// - 其他 Compound（嵌套）
#[derive(Debug, Clone)]
pub struct Compound {
    /// 顶点列表
    pub vertices: Vec<VertexIndex>,
    /// 边列表
    pub edges: Vec<EdgeIndex>,
    /// 面列表
    pub faces: Vec<FaceIndex>,
    /// Shell 列表
    pub shells: Vec<ShellIndex>,
    /// Solid 列表
    pub solids: Vec<SolidIndex>,
    /// 子 Compound 列表
    pub children: Vec<Compound>,
}

impl Compound {
    /// 创建空 Compound
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            edges: Vec::new(),
            faces: Vec::new(),
            shells: Vec::new(),
            solids: Vec::new(),
            children: Vec::new(),
        }
    }

    /// 添加顶点
    pub fn add_vertex(&mut self, vertex: VertexIndex) {
        self.vertices.push(vertex);
    }

    /// 添加边
    pub fn add_edge(&mut self, edge: EdgeIndex) {
        self.edges.push(edge);
    }

    /// 添加面
    pub fn add_face(&mut self, face: FaceIndex) {
        self.faces.push(face);
    }

    /// 添加 Shell
    pub fn add_shell(&mut self, shell: ShellIndex) {
        self.shells.push(shell);
    }

    /// 添加 Solid
    pub fn add_solid(&mut self, solid: SolidIndex) {
        self.solids.push(solid);
    }

    /// 添加子 Compound
    pub fn add_child(&mut self, child: Compound) {
        self.children.push(child);
    }

    /// 检查是否为空
    pub fn is_empty(&self) -> bool {
        self.vertices.is_empty()
            && self.edges.is_empty()
            && self.faces.is_empty()
            && self.shells.is_empty()
            && self.solids.is_empty()
            && self.children.is_empty()
    }

    /// 获取元素总数（递归）
    pub fn element_count(&self) -> usize {
        let mut count = self.vertices.len()
            + self.edges.len()
            + self.faces.len()
            + self.shells.len()
            + self.solids.len();

        for child in &self.children {
            count += child.element_count();
        }

        count
    }

    /// 获取所有顶点（递归）
    pub fn all_vertices(&self) -> Vec<VertexIndex> {
        let mut vertices = self.vertices.clone();

        for child in &self.children {
            vertices.extend(child.all_vertices());
        }

        vertices
    }

    /// 获取所有边（递归）
    pub fn all_edges(&self) -> Vec<EdgeIndex> {
        let mut edges = self.edges.clone();

        for child in &self.children {
            edges.extend(child.all_edges());
        }

        edges
    }

    /// 获取所有面（递归）
    pub fn all_faces(&self) -> Vec<FaceIndex> {
        let mut faces = self.faces.clone();

        for child in &self.children {
            faces.extend(child.all_faces());
        }

        faces
    }

    /// 获取所有 Shell（递归）
    pub fn all_shells(&self) -> Vec<ShellIndex> {
        let mut shells = self.shells.clone();

        for child in &self.children {
            shells.extend(child.all_shells());
        }

        shells
    }

    /// 获取所有 Solid（递归）
    pub fn all_solids(&self) -> Vec<SolidIndex> {
        let mut solids = self.solids.clone();

        for child in &self.children {
            solids.extend(child.all_solids());
        }

        solids
    }

    /// 验证 Compound 的拓扑一致性
    pub fn validate(&self, brep: &BRep) -> bool {
        // 检查所有顶点索引有效
        for &v_idx in &self.vertices {
            if v_idx >= brep.vertices.len() {
                return false;
            }
        }

        // 检查所有边索引有效
        for &e_idx in &self.edges {
            if e_idx >= brep.edges.len() {
                return false;
            }
        }

        // 检查所有面索引有效
        for &f_idx in &self.faces {
            if f_idx >= brep.faces.len() {
                return false;
            }
        }

        // 递归验证子 Compound
        for child in &self.children {
            if !child.validate(brep) {
                return false;
            }
        }

        true
    }

    /// 扁平化 Compound（移除嵌套结构）
    pub fn flatten(&self) -> Compound {
        let mut result = Compound::new();

        result.vertices.extend(&self.vertices);
        result.edges.extend(&self.edges);
        result.faces.extend(&self.faces);
        result.shells.extend(&self.shells);
        result.solids.extend(&self.solids);

        for child in &self.children {
            let flattened = child.flatten();
            result.vertices.extend(&flattened.vertices);
            result.edges.extend(&flattened.edges);
            result.faces.extend(&flattened.faces);
            result.shells.extend(&flattened.shells);
            result.solids.extend(&flattened.solids);
        }

        result
    }

    /// 获取嵌套深度
    pub fn depth(&self) -> usize {
        let mut max_depth = 0;

        for child in &self.children {
            let child_depth = child.depth();
            if child_depth > max_depth {
                max_depth = child_depth;
            }
        }

        max_depth + 1
    }
}

impl Default for Compound {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compound_creation() {
        let compound = Compound::new();
        assert!(compound.is_empty());
    }

    #[test]
    fn test_add_elements() {
        let mut compound = Compound::new();
        compound.add_vertex(0);
        compound.add_edge(1);
        compound.add_face(2);
        compound.add_shell(3);
        compound.add_solid(4);

        assert_eq!(compound.vertices.len(), 1);
        assert_eq!(compound.edges.len(), 1);
        assert_eq!(compound.faces.len(), 1);
        assert_eq!(compound.shells.len(), 1);
        assert_eq!(compound.solids.len(), 1);
        assert!(!compound.is_empty());
    }

    #[test]
    fn test_element_count() {
        let mut compound = Compound::new();
        compound.add_vertex(0);
        compound.add_edge(1);
        compound.add_face(2);

        assert_eq!(compound.element_count(), 3);
    }

    #[test]
    fn test_nested_compound() {
        let mut child1 = Compound::new();
        child1.add_vertex(0);
        child1.add_vertex(1);

        let mut child2 = Compound::new();
        child2.add_edge(0);
        child2.add_edge(1);

        let mut parent = Compound::new();
        parent.add_face(0);
        parent.add_child(child1);
        parent.add_child(child2);

        assert_eq!(parent.children.len(), 2);
        assert_eq!(parent.element_count(), 5); // 1 face + 2 vertices + 2 edges
    }

    #[test]
    fn test_all_vertices() {
        let mut child = Compound::new();
        child.add_vertex(0);
        child.add_vertex(1);

        let mut parent = Compound::new();
        parent.add_vertex(2);
        parent.add_child(child);

        let all_vertices = parent.all_vertices();
        assert_eq!(all_vertices.len(), 3);
    }

    #[test]
    fn test_flatten() {
        let mut child1 = Compound::new();
        child1.add_vertex(0);
        child1.add_vertex(1);

        let mut child2 = Compound::new();
        child2.add_vertex(2);

        let mut parent = Compound::new();
        parent.add_vertex(3);
        parent.add_child(child1);
        parent.add_child(child2);

        let flattened = parent.flatten();
        assert_eq!(flattened.vertices.len(), 4);
        assert_eq!(flattened.children.len(), 0);
    }

    #[test]
    fn test_depth() {
        let mut level2 = Compound::new();
        level2.add_vertex(0);

        let mut level1 = Compound::new();
        level1.add_vertex(1);
        level1.add_child(level2);

        let mut level0 = Compound::new();
        level0.add_vertex(2);
        level0.add_child(level1);

        assert_eq!(level0.depth(), 3);
    }

    #[test]
    fn test_validate() {
        let mut brep = BRep::new();
        brep.add_vertex(rcmg_core::XYZ::new(0.0, 0.0, 0.0));
        brep.add_vertex(rcmg_core::XYZ::new(1.0, 0.0, 0.0));

        let mut compound = Compound::new();
        compound.add_vertex(0);
        compound.add_vertex(1);

        assert!(compound.validate(&brep));

        // 添加无效顶点
        compound.add_vertex(999);
        assert!(!compound.validate(&brep));
    }
}
