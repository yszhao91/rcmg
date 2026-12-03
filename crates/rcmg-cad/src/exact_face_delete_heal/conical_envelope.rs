//! 从保留圆锥支撑面和轴向端面恢复有限圆锥台。

mod build;
mod model;
mod provider;
mod recognition;

pub(super) use provider::ConicalEnvelopeHealProvider;
