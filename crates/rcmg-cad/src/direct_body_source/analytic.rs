//! 显式v3入口及共享解析支撑，旧Line/v2入口不暗中扩大意义。
pub(super) mod encode;
mod geometry;
mod planar_relation;
mod support;
use super::{DirectBodySourceError as Error, types::*};
use alloc::string::String;
impl DirectBodySource {
    /// 显式导入本版解析家族；不改变from_brep的旧Line/Plane严格准入。
    pub fn from_analytic_brep(
        topology: &rcmg_topo::BRepTopology,
        tolerance: f32,
        allocator: &mut impl FnMut() -> String,
    ) -> Result<Self, Error> {
        let ownership = super::roots::explicit_ownership(topology, None)?;
        super::validate::analytic_with_roots(topology, tolerance, &ownership)?;
        super::encode::tables(
            topology,
            tolerance,
            ownership.roots(),
            allocator,
            None,
            true,
        )
    }
}
pub(super) use encode::Supports;
pub(super) use geometry::{validate_geometry, wall as certify_wall_geometry};
pub(super) use support::{decode_curve, validate_encoding};
