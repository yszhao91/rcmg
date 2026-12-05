//! 二维线段最近平方距离索引；图元/度量归Geometry，存储与遍历归Spatial。
mod build;
mod model;
mod query;

pub use model::{SegmentIndex2, SegmentIndexError, SegmentIndexOptions};
