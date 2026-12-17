//! 连续有向偏移/笔划轮廓；最终Positive材料裁剪只由Topo完成。
//! 直接适配Clipper2 2.0.1的连续轮廓/连接/端帽，参考iOverlay组织，见NOTICE。
mod build;
mod corner;
mod outline;
mod types;
pub use build::{offset_contour_pieces_with, stroke_pieces, stroke_pieces_with};
pub use corner::offset_join_points;
pub use types::*;
