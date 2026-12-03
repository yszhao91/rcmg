//! 球面包络恢复的内部模型。

use alloc::vec::Vec;

use rcmg_surface::SphericalSurface;
use rcmg_topo::FaceId;

#[derive(Debug, Clone)]
pub(super) struct SphereEnvelope {
    pub(super) sphere: SphericalSurface<f32>,
    pub(super) sources: Vec<FaceId>,
}
