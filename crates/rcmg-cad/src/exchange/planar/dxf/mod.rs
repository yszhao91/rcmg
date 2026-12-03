//! DXF 来源适配、严格文本解析与确定性写出。

mod parser;
#[cfg(feature = "std")]
mod source;
mod types;
mod writer;

pub use parser::read_dxf;
#[cfg(feature = "std")]
pub use source::normalize_dxf_source;
pub use writer::write_dxf;

pub(super) use types::error;
pub use types::{DxfError, DxfReadOptions, DxfWriteOptions};
