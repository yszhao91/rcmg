//! 米制三维折线站位：不可变自有数据、泛型累计长度、采样与区间裁剪。
//!
//! 构建时复制并验证原有 `XYZ<T>`，默认标量为f64；不增加另一套数值类型。
//! 后续只读查询不会沿用宿主可变点列的过期缓存。
//! 输入/输出的长度单位统一为 m，不承担铁路、相机或建模的专有标架策略。
mod prepare;
mod sample;
mod types;

pub use types::{
    PolylinePath, PolylinePathError, PolylinePathLimits, PolylineSample, PolylineVertexSide,
};
