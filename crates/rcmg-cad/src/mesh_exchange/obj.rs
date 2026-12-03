//! Wavefront OBJ/MTL 的唯一编解码实现。

mod decode;
mod document;
mod encode;
mod mtl;

pub(crate) use decode::{decode, parse_document, referenced_attachment_names};
pub(crate) use document::{ObjCorner, ObjDocument, ObjPolygon};
pub(crate) use encode::encode;
