//! 轴（Axis）- 位置 + 方向
//!
//! 在 CAD 和工程几何中，轴是一个基础概念，由一个位置点和一个方向向量定义。
//! 常用于定义旋转轴、对称轴、挤出方向等。

mod axis2;
mod axis3;

pub use axis2::Axis2;
pub use axis3::Axis;

#[cfg(test)]
mod tests;
