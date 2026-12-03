//! 误差受控 B-Rep 边界网格的体积、质心和惯性张量积分。

mod integration;
mod types;
mod validation;

pub use integration::compute_exact_mass_properties;
pub use types::{ExactMassProperties, ExactMassPropertiesError, ExactMassPropertiesOptions};

#[cfg(test)]
mod tests;
