//! 获证Line端口的CAD中性数据投影；单笔Line和多侧壁共用同一native/残差证书。
use super::line::{DirectBodyLineBudget as Budget, DirectBodyLineError as Error};
use alloc::{collections::BTreeMap, vec::Vec};
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::planar_arrangement::PlanarArrangement;
mod atoms;
mod certificate;
mod spans;
pub(super) use atoms::{native_atoms, span_key};
pub(super) use spans::{Span, Spans, build as spans};
pub(super) mod numeric;
mod points;
pub(super) use certificate::build;

#[derive(Clone, Copy)]
pub(super) struct NativeLine<K> {
    pub support: [XYZ<f32>; 2],
    pub range: [f32; 2],
    pub endpoints: [Option<K>; 2],
}
#[derive(Clone, Copy)]
pub(super) struct Pinned {
    pub point: XYZ<f32>,
    pub tolerance: f32,
}
/// 只借来源/native/Key事实；求交、参数舍入、拓扑传播仍由唯一公共Owner提供。
pub(super) trait Projection {
    type Key: Copy + Eq;
    fn plane(&self) -> PlaneSurface<f32>;
    fn line(&self, source: usize) -> Result<NativeLine<Self::Key>, Error>;
    fn pinned(&self, key: Self::Key) -> Result<Pinned, Error>;
    fn overlap_allowed(&self, first: usize, second: usize) -> bool;
}
pub(super) struct Certified<K> {
    pub points: Vec<XYZ<f32>>,
    pub vertices: Vec<Option<K>>,
    pub parameters: BTreeMap<(usize, usize), f32>,
}
