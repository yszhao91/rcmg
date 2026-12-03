//! 格式无关的三角网格、属性和保真度模型。

extern crate alloc;

use alloc::{string::String, vec::Vec};
use rcmg_core::{XY, XYZ};

use super::MeshExchangeError;

/// 支持的网格交换格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshFormat {
    /// Wavefront OBJ 文本及可选 MTL 附件。
    Obj,
    /// ASCII STL。
    StlAscii,
    /// 二进制 STL。
    StlBinary,
}

/// 网格坐标采用的长度单位。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MeshLengthUnit {
    /// 文件未声明单位，调用方也未提供假设。
    #[default]
    Unknown,
    /// 毫米。
    Millimeter,
    /// 厘米。
    Centimeter,
    /// 米。
    Meter,
    /// 英寸。
    Inch,
    /// 英尺。
    Foot,
}

impl MeshLengthUnit {
    /// 返回一个坐标单位对应的米数；未知单位返回 `None`。
    pub fn meters_per_unit(self) -> Option<f32> {
        match self {
            Self::Unknown => None,
            Self::Millimeter => Some(0.001),
            Self::Centimeter => Some(0.01),
            Self::Meter => Some(1.0),
            Self::Inch => Some(0.0254),
            Self::Foot => Some(0.3048),
        }
    }

    /// 计算从当前单位转换到目标单位的坐标比例。
    pub fn scale_to(self, target: Self) -> Option<f32> {
        Some(self.meters_per_unit()? / target.meters_per_unit()?)
    }
}

/// 格式转换时无法保留的语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MeshAttributeLoss {
    /// 顶点法线未被目标格式完整保留。
    Normals,
    /// 纹理坐标未被目标格式保留。
    TexCoords,
    /// 顶点颜色未被目标格式保留。
    Colors,
    /// 材质未被目标格式保留。
    Materials,
    /// 子网格边界或名称未被目标格式保留。
    Submeshes,
    /// 长度单位未写入标准文件语义。
    Unit,
    /// 几何近似误差未写入标准文件语义。
    ApproximationError,
    /// 稀疏属性被填充为默认值以形成稠密顶点流。
    SparseAttributes,
}

/// 稠密、与顶点一一对应的可选属性流。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExchangeMeshAttributes {
    /// 顶点法线；存在时长度必须等于顶点数量。
    pub normals: Option<Vec<XYZ<f32>>>,
    /// 第一套纹理坐标；存在时长度必须等于顶点数量。
    pub tex_coords: Option<Vec<XY<f32>>>,
    /// 线性 RGBA 顶点颜色；存在时长度必须等于顶点数量。
    pub colors: Option<Vec<[f32; 4]>>,
}

/// 可由 OBJ/MTL 等格式表达的基础材质。
#[derive(Debug, Clone, PartialEq)]
pub struct ExchangeMaterial {
    /// 稳定的显示名称。
    pub name: String,
    /// 线性 RGBA 基础色。
    pub base_color: [f32; 4],
    /// 可选漫反射纹理引用。
    pub diffuse_texture: Option<String>,
}

impl ExchangeMaterial {
    /// 创建白色不透明材质。
    pub fn named(name: impl Into<String>) -> Self {
        Self { name: name.into(), base_color: [1.0; 4], diffuse_texture: None }
    }
}

/// 单个连续索引范围及其材质绑定。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExchangeSubmesh {
    /// 子网格名称。
    pub name: String,
    /// 在全局索引流中的起始位置。
    pub index_start: u32,
    /// 索引数量，必须是三的倍数。
    pub index_count: u32,
    /// 材质表索引。
    pub material: Option<u32>,
}

/// 来源、单位、误差预算和保真度信息。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MeshExchangeMetadata {
    /// 当前坐标数据采用的长度单位。
    pub unit: MeshLengthUnit,
    /// 当前数据的来源或目标格式。
    pub format: Option<MeshFormat>,
    /// 相对精确来源的最大已知几何误差；未知时为 `None`。
    pub max_geometric_error: Option<f32>,
    /// 来源对象或文件中的名称。
    pub source_name: Option<String>,
    /// 本次转换明确丢失或规范化的语义。
    pub losses: Vec<MeshAttributeLoss>,
}

/// 格式无关、三角化后的交换网格。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExchangeMesh {
    /// 对象名称。
    pub name: String,
    /// 顶点位置。
    pub positions: Vec<XYZ<f32>>,
    /// 稠密顶点属性。
    pub attributes: ExchangeMeshAttributes,
    /// 三角形索引，每三个索引组成一个三角形。
    pub indices: Vec<u32>,
    /// 连续且覆盖索引流的子网格；空值表示单一隐式子网格。
    pub submeshes: Vec<ExchangeSubmesh>,
    /// 材质表。
    pub materials: Vec<ExchangeMaterial>,
    /// 交换元数据。
    pub metadata: MeshExchangeMetadata,
}

impl ExchangeMesh {
    /// 返回三角形数量。
    pub fn triangle_count(&self) -> usize { self.indices.len() / 3 }

    /// 验证统一模型全部结构不变量。
    pub fn validate(&self) -> Result<(), MeshExchangeError> {
        if !self.indices.len().is_multiple_of(3) {
            return Err(MeshExchangeError::InvalidMesh("索引数量不是三的倍数".into()));
        }
        if self.positions.iter().any(|p| !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite()) {
            return Err(MeshExchangeError::InvalidMesh("顶点包含非有限坐标".into()));
        }
        let vertex_count = self.positions.len();
        for (name, length) in [
            ("法线", self.attributes.normals.as_ref().map(Vec::len)),
            ("纹理坐标", self.attributes.tex_coords.as_ref().map(Vec::len)),
            ("顶点颜色", self.attributes.colors.as_ref().map(Vec::len)),
        ] {
            if length.is_some_and(|value| value != vertex_count) {
                return Err(MeshExchangeError::InvalidMesh(alloc::format!("{name}数量与顶点不一致")));
            }
        }
        if self.indices.iter().any(|&index| index as usize >= vertex_count) {
            return Err(MeshExchangeError::InvalidMesh("索引越界".into()));
        }
        if let Some(error) = self.metadata.max_geometric_error
            && (!error.is_finite() || error < 0.0)
        {
            return Err(MeshExchangeError::InvalidMesh("几何误差必须是有限非负数".into()));
        }
        self.validate_submeshes()
    }

    fn validate_submeshes(&self) -> Result<(), MeshExchangeError> {
        let mut cursor = 0_u32;
        for submesh in &self.submeshes {
            if submesh.index_start != cursor || submesh.index_count % 3 != 0 {
                return Err(MeshExchangeError::InvalidMesh("子网格必须连续且按三角形对齐".into()));
            }
            cursor = cursor.checked_add(submesh.index_count).ok_or(MeshExchangeError::IndexOverflow)?;
            if submesh.material.is_some_and(|index| index as usize >= self.materials.len()) {
                return Err(MeshExchangeError::InvalidMesh("子网格材质索引越界".into()));
            }
        }
        if !self.submeshes.is_empty() && cursor as usize != self.indices.len() {
            return Err(MeshExchangeError::InvalidMesh("子网格未完整覆盖索引流".into()));
        }
        Ok(())
    }
}

/// 网格导入时由调用方提供的格式外语义。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MeshExchangeOptions {
    /// 无单位格式采用的单位假设。
    pub assumed_unit: MeshLengthUnit,
    /// 已知来源误差；未知时为 `None`。
    pub max_geometric_error: Option<f32>,
}

/// 网格交换附件，例如 OBJ 对应的 MTL。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeshExchangeAttachment {
    /// 附件文件名。
    pub name: String,
    /// MIME 类型。
    pub media_type: &'static str,
    /// 附件内容。
    pub bytes: Vec<u8>,
}

/// 完成编码的主文件、附件和保真度报告。
#[derive(Debug, Clone, PartialEq)]
pub struct MeshExchangePayload {
    /// 主文件内容。
    pub bytes: Vec<u8>,
    /// 主文件 MIME 类型。
    pub media_type: &'static str,
    /// 建议扩展名。
    pub extension: &'static str,
    /// 伴随文件。
    pub attachments: Vec<MeshExchangeAttachment>,
    /// 目标格式和转换损失。
    pub metadata: MeshExchangeMetadata,
}
