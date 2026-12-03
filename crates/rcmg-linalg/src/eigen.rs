//! 有符号对称特征分解；固定2/3/4维共用同一数值核。
mod fixed2;
mod fixed3;
mod fixed4;
#[cfg(test)]
mod tests;
pub use fixed2::Eigen2;
pub use fixed3::Eigen3;
pub use fixed4::Eigen4;
