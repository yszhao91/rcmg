//! 旧 STL API 的兼容门面。
//!
//! 新代码应使用 [`crate::mesh_exchange`]。本模块不再维护独立 STL 编解码器。

extern crate alloc;

use alloc::{string::String, vec, vec::Vec};
use rcmg_core::{RcmgError, Result, XYZ};

use crate::mesh_exchange::{
    ExchangeMesh, ExchangeMeshAttributes, ExchangeSubmesh, MeshExchangeOptions, MeshFormat,
    decode_mesh, encode_mesh,
};

/// STL 三角形面片。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StlTriangle {
    /// 面法线。
    pub normal: XYZ<f32>,
    /// 三个顶点。
    pub vertices: [XYZ<f32>; 3],
    /// 二进制 STL 属性字节计数。
    pub attribute_byte_count: u16,
}

impl StlTriangle {
    /// 创建三角形。
    pub fn new(normal: XYZ<f32>, vertices: [XYZ<f32>; 3]) -> Self {
        Self { normal, vertices, attribute_byte_count: 0 }
    }

    /// 按几何顶点计算单位法线。
    pub fn compute_normal(&self) -> XYZ<f32> {
        let value = (self.vertices[1] - self.vertices[0]).cross(self.vertices[2] - self.vertices[0]);
        let length = value.length();
        if length > 1.0e-10 { value / length } else { XYZ::new(0.0, 0.0, 1.0) }
    }

    /// 检查存储法线与几何法线是否一致。
    pub fn validate_normal(&self, tolerance: f32) -> bool {
        let expected = self.compute_normal();
        (self.normal.x - expected.x).abs() < tolerance
            && (self.normal.y - expected.y).abs() < tolerance
            && (self.normal.z - expected.z).abs() < tolerance
    }

    /// 返回三角形面积。
    pub fn area(&self) -> f32 {
        (self.vertices[1] - self.vertices[0]).cross(self.vertices[2] - self.vertices[0]).length() * 0.5
    }
}

/// STL 文档兼容类型。
#[derive(Debug, Clone, Default)]
pub struct StlFile {
    /// 实体名称。
    pub header: String,
    /// 三角形列表。
    pub triangles: Vec<StlTriangle>,
}

impl StlFile {
    /// 创建空 STL 文档。
    pub fn new(header: String) -> Self { Self { header, triangles: Vec::new() } }
    /// 添加三角形。
    pub fn add_triangle(&mut self, triangle: StlTriangle) { self.triangles.push(triangle); }
    /// 返回三角形数量。
    pub fn triangle_count(&self) -> usize { self.triangles.len() }
    /// 返回总表面积。
    pub fn total_area(&self) -> f32 { self.triangles.iter().map(StlTriangle::area).sum() }

    /// 返回轴对齐包围盒。
    pub fn bounding_box(&self) -> Option<(XYZ<f32>, XYZ<f32>)> {
        let first = *self.triangles.first()?.vertices.first()?;
        let mut min = first;
        let mut max = first;
        for vertex in self.triangles.iter().flat_map(|triangle| triangle.vertices) {
            min.x = min.x.min(vertex.x); min.y = min.y.min(vertex.y); min.z = min.z.min(vertex.z);
            max.x = max.x.max(vertex.x); max.y = max.y.max(vertex.y); max.z = max.z.max(vertex.z);
        }
        Some((min, max))
    }

    /// 检查全部法线。
    pub fn validate_normals(&self, tolerance: f32) -> bool {
        self.triangles.iter().all(|triangle| triangle.validate_normal(tolerance))
    }

    /// 使用统一编码器生成 ASCII STL。
    pub fn to_ascii(&self) -> String {
        let payload = encode_mesh(&self.as_mesh(), MeshFormat::StlAscii).expect("兼容 STL 模型始终有效");
        String::from_utf8(payload.bytes).expect("ASCII STL 编码始终是 UTF-8")
    }

    /// 使用统一编码器生成二进制 STL。
    pub fn to_binary(&self) -> Vec<u8> {
        encode_mesh(&self.as_mesh(), MeshFormat::StlBinary).expect("兼容 STL 模型始终有效").bytes
    }

    /// 使用统一解码器读取二进制 STL。
    pub fn from_binary(data: &[u8]) -> Result<Self> {
        let mesh = decode_mesh(data, &[], MeshFormat::StlBinary, MeshExchangeOptions::default())
            .map_err(|error| RcmgError::ParseError(error.to_string()))?;
        Ok(Self::from_mesh(&mesh))
    }

    fn as_mesh(&self) -> ExchangeMesh {
        let mut positions = Vec::with_capacity(self.triangles.len() * 3);
        let mut normals = Vec::with_capacity(self.triangles.len() * 3);
        let mut indices = Vec::with_capacity(self.triangles.len() * 3);
        for triangle in &self.triangles {
            for vertex in triangle.vertices {
                positions.push(vertex);
                normals.push(triangle.normal);
                indices.push(indices.len() as u32);
            }
        }
        let index_count = indices.len() as u32;
        ExchangeMesh {
            name: self.header.clone(),
            positions,
            attributes: ExchangeMeshAttributes { normals: Some(normals), ..ExchangeMeshAttributes::default() },
            indices,
            submeshes: vec![ExchangeSubmesh { name: "solid".into(), index_start: 0, index_count, material: None }],
            ..ExchangeMesh::default()
        }
    }

    fn from_mesh(mesh: &ExchangeMesh) -> Self {
        let triangles = mesh.indices.as_chunks::<3>().0.iter().map(|indices| {
            let vertices = [
                mesh.positions[indices[0] as usize],
                mesh.positions[indices[1] as usize],
                mesh.positions[indices[2] as usize],
            ];
            let mut triangle = StlTriangle::new(XYZ::new(0.0, 0.0, 0.0), vertices);
            triangle.normal = triangle.compute_normal();
            triangle
        }).collect();
        Self { header: mesh.name.clone(), triangles }
    }
}
