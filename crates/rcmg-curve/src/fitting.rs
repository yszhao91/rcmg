//! 曲线拟合：共享基函数、公共线性求解及真实样本残差验收。
//!
//! 三个入口均返回Result；求解失败不再生成零控制点，次数不足不再静默降阶。
//! 成功结果的error是RMS，max_error是最大样本距离，单位与输入一致。
//! 这是原公开返回类型的明确升级，调用方必须处理错误；没有旧吞错兼容入口。
mod approximation;
mod basis;
mod common;
mod interpolation;
mod solve;
mod types;

pub use approximation::{fit_approximation, fit_bezier_least_squares};
pub use interpolation::fit_interpolation;
pub use types::{FitError, FitResult};

#[cfg(test)]
mod tests;
