//! OBJ 语法级中间文档，仅用于共享解析与兼容门面。

extern crate alloc;

use alloc::{string::String, vec::Vec};
use rcmg_core::{XY, XYZ};

#[derive(Debug, Clone, Copy)]
pub(crate) struct ObjCorner {
    pub(crate) position: usize,
    pub(crate) tex_coord: Option<usize>,
    pub(crate) normal: Option<usize>,
}

#[derive(Debug, Clone)]
pub(crate) struct ObjPolygon {
    pub(crate) corners: Vec<ObjCorner>,
    pub(crate) group: String,
    pub(crate) material: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ObjDocument {
    pub(crate) name: String,
    pub(crate) positions: Vec<XYZ<f32>>,
    pub(crate) colors: Vec<Option<[f32; 4]>>,
    pub(crate) tex_coords: Vec<XY<f32>>,
    pub(crate) normals: Vec<XYZ<f32>>,
    pub(crate) polygons: Vec<ObjPolygon>,
}
