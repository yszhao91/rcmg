//! 固定矩阵SVD公开包装；固定/动态入口共用原spectral数值Owner。
mod fixed3;
mod fixed4;
#[cfg(test)]
mod tests;
pub use fixed3::SVD3;
pub use fixed4::SVD4;
