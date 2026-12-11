//! 同一积分Owner；固定规则与自适应各有明确的误差/预算合同。
mod adaptive;
mod arithmetic;
mod fixed;
mod monte_carlo;
pub use adaptive::{
    IntegrationError, IntegrationOptions, IntegrationReport, adaptive_simpson,
    adaptive_simpson_with,
};
pub use fixed::{FixedRule, gauss_legendre_5, integrate_fixed_with, simpson, trapezoidal};
pub use monte_carlo::{monte_carlo, monte_carlo_with};
#[cfg(test)]
mod tests;
