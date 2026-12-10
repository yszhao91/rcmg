//! 有预算的凸体 GJK 接近查询；未决不等于分离。
//!
//! 坐标统一为 m，支撑映射须描述非空紧凸集。不是凹体布尔或 EPA 穿透求解。

mod query;
mod simplex;
mod support;
mod types;

pub use support::SupportFunction;
pub use types::{GjkError, GjkOptions, GjkReport, GjkStatus, GjkStopReason};

/// GJK 查询入口；不隐式把未决压成布尔值。
pub struct GJK;

impl GJK {
    /// 判断最小距离是否在给定米制容差内，而非求穿透深度。
    /// 先校验选项/内置形状；零预算不调用支撑回调，返回未决。
    /// 距离估计是数值查询记录，不是严格区间算术证书。
    pub fn query<A: SupportFunction, B: SupportFunction>(
        first: &A,
        second: &B,
        options: GjkOptions,
    ) -> Result<GjkReport, GjkError> {
        query::run(first, second, options)
    }
}

#[cfg(test)]
mod tests;
