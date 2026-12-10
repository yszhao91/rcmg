//! 局部三维 NDT：目标统计模型准备一次，解析导数交给原 Optim LM 求解。
//!
//! 分布构造和似然形式参考 PCL 1.15.1（3346843ea6b97697a1577293aa9cdf236b5c7ffb），
//! 不是其 C++ 运行时封装。采用所在格及其 26 邻格；邻格集合切换处目标分段光滑。
//! 不承诺全局配准或刚体唯一性，停止原因、重叠数和最终模型得分须共同解释。
mod evaluate;
mod grid;
mod parameters;
mod solver;
mod types;

pub use grid::NdtTarget;
pub use solver::ndt;
pub use types::{NdtCell, NdtOptions, NdtReport, NdtScore, NdtTargetOptions};
