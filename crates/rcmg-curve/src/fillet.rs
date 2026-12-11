//! 两条相邻直边的恒半径圆角；曲线、实体滚边及变半径曲面不属于本核。
//!
//! 坐标、半径、切点截距及离散容差均使用调用者相同的长度单位。
//! 圆弧求值复用 `CircleArc`，本模块只负责切点构造与采样预算。

mod bounds;
mod construction;
mod polyline;
mod sampling;
#[cfg(test)]
mod tests;

pub(crate) use bounds::fit_tangent_distance;
pub use construction::{ConstantFillet, FilletError, constant_fillet};
pub use polyline::fillet_polyline;
