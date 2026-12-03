//! 空间填充曲线编码与确定性空间排序。
//!
//! 本模块只拥有通用编码、量化和排序，不包含 BVH、点云或外存业务语义。

mod morton;

pub use morton::{
    MORTON_3D_AXIS_BITS, MORTON_3D_AXIS_MAX, MortonCode2, MortonCode3, MortonCoordinates2,
    MortonCoordinates3, MortonEntry, MortonError, MortonQuantizer3, order_points_by_morton,
};
