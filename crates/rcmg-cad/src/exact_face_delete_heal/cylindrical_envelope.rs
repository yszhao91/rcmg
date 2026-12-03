//! 从保留圆柱支撑面和轴向端面恢复有限圆柱。

mod build;
mod model;
mod provider;
mod recognition;

pub(super) use provider::CylindricalEnvelopeHealProvider;
