//! 游戏采样策略；低差异序列唯一正文已归Stats，不保留旧同义转发。
pub mod blue_noise;
pub mod importance;
pub mod stratified;
#[cfg(test)]
mod tests;
