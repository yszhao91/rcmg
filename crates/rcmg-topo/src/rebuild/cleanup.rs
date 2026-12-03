//! 调用者主动请求的三角面清理，不由严格重建隐式调用。
use super::{TopologyMesh, TopologyRebuildError, validation};
use alloc::vec::Vec;

impl TopologyMesh {
    /// 移除索引序列完全相同的重复面，保留首个来源顺序。
    pub fn remove_duplicate_faces(&mut self) {
        let mut unique_faces = Vec::new();
        for face in &self.faces {
            if !unique_faces.contains(face) {
                unique_faces.push(*face);
            }
        }
        self.faces = unique_faces;
    }

    /// 显式移除严格零面积面并返回移除数，不使用固定面积阈值。
    ///
    /// 引用、坐标或公共谓词无效时原网格保持不变；未知不能当作退化过滤。
    pub fn remove_degenerate_faces(&mut self) -> Result<usize, TopologyRebuildError> {
        let mut retained = Vec::with_capacity(self.faces.len());
        for (face, value) in self.faces.iter().enumerate() {
            if !validation::face_is_degenerate(self, face)? {
                retained.push(*value);
            }
        }
        let removed = self.faces.len() - retained.len();
        self.faces = retained;
        Ok(removed)
    }

    /// 旧法向修复入口，当前不改变网格；不能据此宣称法向已获认证。
    pub fn fix_normals(&mut self) {
        // 法向传播尚未实现；严格重建保持源面绕序，不调用本入口伪装修复。
    }
}
