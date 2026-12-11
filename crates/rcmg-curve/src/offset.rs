//! 有预算的原生参数曲线采样偏移，不自动闭合、不假称净材料修复。
//! 净轮廓/孔/自交正规化归Topo材料域Owner，stroke提供直边笔划片。
mod evaluate;
mod sampling;
pub(crate) use evaluate::{finite_point, interpolate, normal_from_unit_tangent};
pub mod stroke;
mod turns;
mod types;
pub use sampling::sample_offset_curve;
pub use types::{OffsetCurve, OffsetDirection, OffsetError, OffsetOptions, OffsetSampling};
#[cfg(test)]
mod tests;

pub use turns::displace_polyline_turns;
