//! 扩展参数化特征公共入口。
//!
//! 每种特征独立实现 `Feature`，共享网格依赖和边过渡适配层，不在聚合文件中承载算法。

#[path = "features_parametric_extended/chamfer.rs"]
mod chamfer_feature;
#[path = "features_parametric_extended/fillet.rs"]
mod fillet_feature;
#[path = "features_parametric_extended/loft.rs"]
mod loft_feature;
#[path = "features_parametric_extended/shared.rs"]
mod shared;
#[path = "features_parametric_extended/sweep.rs"]
mod sweep_feature;

pub use chamfer_feature::ChamferFeature;
pub use fillet_feature::FilletFeature;
pub use loft_feature::LoftFeature;
pub use sweep_feature::SweepFeature;

#[cfg(test)]
#[path = "features_parametric_extended/tests.rs"]
mod tests;
