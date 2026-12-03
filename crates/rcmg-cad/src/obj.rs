//! 旧 OBJ 文档 API 的兼容门面。
//!
//! 新代码应使用 [`crate::mesh_exchange`]。本模块与统一交换层共享同一个语法解析器。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::{RcmgError, Result, XY, XYZ};

use crate::mesh_exchange::obj::parse_document;

/// OBJ 多边形面，索引从零开始。
#[derive(Debug, Clone)]
pub struct ObjFace {
    /// 顶点索引。
    pub vertices: Vec<usize>,
    /// 纹理坐标索引；缺少时该列表可短于顶点列表。
    pub texcoords: Vec<usize>,
    /// 法线索引；缺少时该列表可短于顶点列表。
    pub normals: Vec<usize>,
}

/// OBJ 语法级文档。
#[derive(Debug, Clone, Default)]
pub struct ObjFile {
    vertices: Vec<XYZ<f32>>,
    texcoords: Vec<XY<f32>>,
    normals: Vec<XYZ<f32>>,
    faces: Vec<ObjFace>,
}

impl ObjFile {
    /// 创建空文档。
    pub fn new() -> Self { Self::default() }

    /// 使用统一 OBJ 解析器读取文档。
    pub fn parse(content: &str) -> Result<Self> {
        let document = parse_document(content.as_bytes())
            .map_err(|error| RcmgError::ParseError(error.to_string()))?;
        let faces = document.polygons.iter().map(|polygon| ObjFace {
            vertices: polygon.corners.iter().map(|corner| corner.position).collect(),
            texcoords: polygon.corners.iter().filter_map(|corner| corner.tex_coord).collect(),
            normals: polygon.corners.iter().filter_map(|corner| corner.normal).collect(),
        }).collect();
        Ok(Self { vertices: document.positions, texcoords: document.tex_coords, normals: document.normals, faces })
    }

    /// 返回顶点位置。
    pub fn vertices(&self) -> &[XYZ<f32>] { &self.vertices }
    /// 返回纹理坐标。
    pub fn texcoords(&self) -> &[XY<f32>] { &self.texcoords }
    /// 返回法线。
    pub fn normals(&self) -> &[XYZ<f32>] { &self.normals }
    /// 返回原始多边形面。
    pub fn faces(&self) -> &[ObjFace] { &self.faces }
    /// 添加顶点。
    pub fn add_vertex(&mut self, vertex: XYZ<f32>) { self.vertices.push(vertex); }
    /// 添加纹理坐标。
    pub fn add_texcoord(&mut self, texcoord: XY<f32>) { self.texcoords.push(texcoord); }
    /// 添加法线。
    pub fn add_normal(&mut self, normal: XYZ<f32>) { self.normals.push(normal); }
    /// 添加多边形面。
    pub fn add_face(&mut self, face: ObjFace) { self.faces.push(face); }
}
