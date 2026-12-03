//! 示例叶按原计算 Owner 拆分；此文件只做装配。
mod linear_solve;
pub use linear_solve::linear_solve;
mod integration;
pub use integration::integration;
mod normal;
pub use normal::normal;
mod tensor;
pub use tensor::tensor;
mod optimization;
pub use optimization::optimization;
