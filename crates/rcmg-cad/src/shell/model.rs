//! 抽壳参数、结果与错误契约。

use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

/// 抽壳错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShellError {
    /// 壁厚不是正有限值。
    InvalidThickness,
    /// 曲面偏移发生退化。
    OffsetFailed,
    /// 移除面索引越界。
    InvalidFaceIndex,
    /// 面引用了不存在的顶点。
    InvalidVertexIndex,
    /// 输入包含非流形边或无效拓扑。
    TopologyError,
}

impl core::fmt::Display for ShellError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidThickness => write!(f, "抽壳壁厚必须是正有限值"),
            Self::OffsetFailed => write!(f, "抽壳偏移发生退化或法向不确定"),
            Self::InvalidFaceIndex => write!(f, "移除面索引越界"),
            Self::InvalidVertexIndex => write!(f, "三角面引用的顶点索引越界"),
            Self::TopologyError => write!(f, "抽壳输入包含非流形拓扑"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for ShellError {}

/// 拐角偏移策略。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CornerType {
    /// 通过相邻面偏移平面的斜接方向保持名义壁厚。
    Sharp,
    /// 使用面积加权平均法向形成圆滑近似。
    Rounded,
}

/// 网格抽壳参数。
#[derive(Debug, Clone)]
pub struct ShellParams<T: FloatScalar> {
    /// 正壁厚。单侧抽壳向内偏移，双侧抽壳沿两侧各偏移一半。
    pub thickness: T,
    /// 创建开口时需要移除的输入面索引。
    pub faces_to_remove: Vec<usize>,
    /// 是否从原始中面向两侧等距偏移。
    pub two_sided: bool,
    /// 拐角偏移策略。
    pub corner_type: CornerType,
}

impl<T: FloatScalar> Default for ShellParams<T> {
    fn default() -> Self {
        Self {
            thickness: T::ONE,
            faces_to_remove: Vec::new(),
            two_sided: false,
            corner_type: CornerType::Sharp,
        }
    }
}

impl<T: FloatScalar> ShellParams<T> {
    pub(super) fn validate(&self, face_count: usize) -> Result<(), ShellError> {
        if self.thickness <= T::ZERO || !finite(self.thickness) {
            return Err(ShellError::InvalidThickness);
        }
        if self
            .faces_to_remove
            .iter()
            .any(|index| *index >= face_count)
        {
            return Err(ShellError::InvalidFaceIndex);
        }
        Ok(())
    }
}

fn finite<T: FloatScalar>(value: T) -> bool {
    value.abs() < T::ONE / T::ZERO
}

/// 分层抽壳结果。
#[derive(Debug, Clone, PartialEq)]
pub struct ShellResult<T: FloatScalar> {
    /// 外层顶点。
    pub outer_vertices: Vec<XYZ<T>>,
    /// 内层顶点。
    pub inner_vertices: Vec<XYZ<T>>,
    /// 使用外层局部索引的外层三角形。
    pub outer_faces: Vec<[usize; 3]>,
    /// 使用内层局部索引的内层三角形。
    pub inner_faces: Vec<[usize; 3]>,
    /// 使用“外层顶点后接内层顶点”的组合索引的封边三角形。
    pub side_faces: Vec<[usize; 3]>,
}

impl<T: FloatScalar> ShellResult<T> {
    /// 生成索引空间一致、可直接渲染或交换的组合网格。
    pub fn combined_mesh(&self) -> ShellMesh<T> {
        let outer_count = self.outer_vertices.len();
        let mut vertices = self.outer_vertices.clone();
        vertices.extend(self.inner_vertices.iter().copied());
        let mut faces = self.outer_faces.clone();
        faces.extend(self.inner_faces.iter().map(|face| {
            [
                face[0] + outer_count,
                face[1] + outer_count,
                face[2] + outer_count,
            ]
        }));
        faces.extend(self.side_faces.iter().copied());
        ShellMesh { vertices, faces }
    }
}

/// 索引空间统一的抽壳网格。
#[derive(Debug, Clone, PartialEq)]
pub struct ShellMesh<T: FloatScalar> {
    /// 组合顶点。
    pub vertices: Vec<XYZ<T>>,
    /// 组合三角形。
    pub faces: Vec<[usize; 3]>,
}
