//! 特征树和依赖图；原公开路径保持，执行职责分属原作者与重算模块。
mod author;
mod dependency;
mod recompute;

pub use author::FeatureTree;
pub use dependency::DependencyGraph;

#[cfg(test)]
mod tests;
