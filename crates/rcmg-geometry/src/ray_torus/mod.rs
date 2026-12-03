//! 任意轴环面支撑面的直线求交。
//!
//! 统一参数 `p(t) = origin + direction * t`，不要求单位方向，返回全部
//! 实参数（含负值），Game/CAD 各自处理射线范围和拓扑材料域。
//! 四次系数与根计数使用Scalar的有界展开式；参数区间与最终f32点仍受输出精度约束。

mod coefficients;
mod conditioning;
mod model;
mod residual;
mod solve;

pub use model::{TorusIntersectionError, TorusIntersectionOptions};
pub use solve::torus_line_intersections;
