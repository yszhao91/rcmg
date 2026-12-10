//! 确定性低差异序列/点集；含第零点，输入输出均无量纲。
//!
//! 算法公式参考PBRT第四版8.6及pbrt-v4 20e41fd83789f12550e2c31b2047898c9e20e46c。
//! 本模块为自有Rust实现，不复制PBRT运行时、置换表或随机扰乱器。
mod radical_inverse;
mod sequences;
mod sobol;
pub use radical_inverse::{RadicalInverse, SamplingError};
pub use sequences::{halton2, halton3, hammersley_hemisphere, hammersley2};
pub use sobol::Sobol2;
