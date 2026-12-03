//! 圆柱包络恢复的内部模型。

use alloc::vec::Vec;

use rcmg_core::XYZ;
use rcmg_surface::CylindricalSurface;
use rcmg_topo::FaceId;

#[derive(Debug, Clone)]
pub(super) struct CylinderEnvelope {
    pub(super) cylinder: CylindricalSurface<f32>,
    pub(super) axis: XYZ<f32>,
    pub(super) minimum: f32,
    pub(super) maximum: f32,
    pub(super) cylinder_sources: Vec<FaceId>,
    pub(super) minimum_sources: Vec<FaceId>,
    pub(super) maximum_sources: Vec<FaceId>,
}
