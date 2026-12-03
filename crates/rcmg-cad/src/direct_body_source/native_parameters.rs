//! 原生参数关联的唯一Codec/稠密计划认证；不分配ID、不拥有第二份几何。
mod codec;
mod draft;
pub use codec::native_parameter_entry_count;
pub(super) use codec::{decode, native_parameter_row_count, preflight};
pub(super) use draft::{NativeParameterDraft, certify_drafts};

#[cfg(test)]
mod tests;
