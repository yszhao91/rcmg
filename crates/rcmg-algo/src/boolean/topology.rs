//! 拓扑重建
//!
//! 从交线重建拓扑结构

extern crate alloc;
use super::bsp::{BSPTree, Face, FaceLocation};
use alloc::vec::Vec;
use rcmg_core::FloatScalar;

/// 布尔运算类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BooleanOperation {
    /// 并集
    Union,
    /// 交集
    Intersection,
    /// 差集（A - B）
    Difference,
}

/// 拓扑构建器
#[derive(Debug)]
pub struct TopologyBuilder {
    /// 面片分类结果
    pub classification: Option<FaceClassification>,
}

impl TopologyBuilder {
    /// 创建新的拓扑构建器
    pub fn new() -> Self {
        Self {
            classification: None,
        }
    }

    /// 对两组面进行布尔运算
    pub fn boolean_operation<T: FloatScalar>(
        &mut self,
        faces_a: Vec<Face<T>>,
        faces_b: Vec<Face<T>>,
        operation: BooleanOperation,
    ) -> Result<Vec<Face<T>>, super::BooleanError> {
        // 构建 BSP 树
        let tree_a = BSPTree::try_build(faces_a.clone(), T::from_f32(1e-6))
            .map_err(|_| super::BooleanError::NumericalError)?;
        let tree_b = BSPTree::try_build(faces_b.clone(), T::from_f32(1e-6))
            .map_err(|_| super::BooleanError::NumericalError)?;

        // 分类面片
        let mut classification = FaceClassification::empty();

        // 分类 A 的面相对于 B
        for (i, face) in faces_a.iter().enumerate() {
            match tree_b
                .classify_face(face)
                .map_err(|_| super::BooleanError::NumericalError)?
            {
                FaceLocation::Front => classification.outside_b.push(i),
                FaceLocation::Back => classification.inside_b.push(i),
                FaceLocation::Coplanar => classification.on_boundary.push(i),
                FaceLocation::Spanning => {
                    // 跨越边界的面需要分割
                    classification.on_boundary.push(i);
                }
            }
        }

        // 分类 B 的面相对于 A
        let offset = faces_a.len();
        for (i, face) in faces_b.iter().enumerate() {
            match tree_a
                .classify_face(face)
                .map_err(|_| super::BooleanError::NumericalError)?
            {
                FaceLocation::Front => classification.outside_a.push(offset + i),
                FaceLocation::Back => classification.inside_a.push(offset + i),
                FaceLocation::Coplanar => classification.on_boundary.push(offset + i),
                FaceLocation::Spanning => {
                    classification.on_boundary.push(offset + i);
                }
            }
        }

        self.classification = Some(classification.clone());

        // 根据布尔运算类型选择面片
        let mut result = Vec::new();
        let all_faces: Vec<_> = faces_a.into_iter().chain(faces_b).collect();

        match operation {
            BooleanOperation::Union => {
                // 并集：A 外部于 B + B 外部于 A
                for &i in &classification.outside_b {
                    result.push(all_faces[i].clone());
                }
                for &i in &classification.outside_a {
                    result.push(all_faces[i].clone());
                }
            }
            BooleanOperation::Intersection => {
                // 交集：A 内部于 B + B 内部于 A
                for &i in &classification.inside_b {
                    result.push(all_faces[i].clone());
                }
                for &i in &classification.inside_a {
                    result.push(all_faces[i].clone());
                }
            }
            BooleanOperation::Difference => {
                // 差集：A 外部于 B + B 内部于 A（反向）
                for &i in &classification.outside_b {
                    result.push(all_faces[i].clone());
                }
                for &i in &classification.inside_a {
                    // 反向面的法向量
                    let face = &all_faces[i];
                    let reversed = Face::new(face.vertices[0], face.vertices[2], face.vertices[1]);
                    result.push(reversed);
                }
            }
        }

        Ok(result)
    }
}

impl Default for TopologyBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// 面片分类结果
#[derive(Debug, Clone)]
pub struct FaceClassification {
    /// 在 A 内部的面
    pub inside_a: Vec<usize>,
    /// 在 B 内部的面
    pub inside_b: Vec<usize>,
    /// 在 A 外部的面
    pub outside_a: Vec<usize>,
    /// 在 B 外部的面
    pub outside_b: Vec<usize>,
    /// 在边界上的面
    pub on_boundary: Vec<usize>,
}

impl FaceClassification {
    /// 创建空的分类结果
    pub fn empty() -> Self {
        Self {
            inside_a: Vec::new(),
            inside_b: Vec::new(),
            outside_a: Vec::new(),
            outside_b: Vec::new(),
            on_boundary: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests;
