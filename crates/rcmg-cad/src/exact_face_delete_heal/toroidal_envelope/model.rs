//! 环面包络恢复的内部模型。

use alloc::vec::Vec;

use rcmg_surface::ToroidalSurface;
use rcmg_topo::FaceId;

#[derive(Debug, Clone)]
pub(super) struct TorusEnvelope {
    pub(super) torus: ToroidalSurface<f32>,
    pub(super) sources: Vec<FaceId>,
}
