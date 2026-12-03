//! 参数化基础特征公共入口。

#[path = "features_parametric/extrude.rs"]
mod extrude_feature;
#[path = "features_parametric/revolve.rs"]
mod revolve_feature;
#[path = "features_parametric/value.rs"]
mod value;

pub use extrude_feature::ExtrudeFeature;
pub use revolve_feature::RevolveFeature;
pub use value::{ParametricValue, RevolveAngle};

#[cfg(test)]
#[path = "features_parametric/tests.rs"]
mod tests;
