//! 完整环体的解析 B-Rep 构造。

use alloc::format;
use alloc::string::ToString;

use rcmg_topo::CurveGeometry;

use crate::{ExactProfileEdge, ExactProfileLoop, ExactProfileRegion, revolve_exact_regions};

use super::super::axis_geometry::{perpendicular, unit};
use super::model::TorusEnvelope;
use crate::exact_face_delete_heal::ExactDeleteFaceHealError;

pub(super) fn build_torus(
    source_name: &str,
    envelope: &TorusEnvelope,
    tolerance: f32,
) -> Result<rcmg_topo::BRepTopology, ExactDeleteFaceHealError> {
    let axis = unit(envelope.torus.axis).ok_or_else(|| {
        ExactDeleteFaceHealError::ToroidalEnvelopeRebuild("无法归一化环面轴".to_string())
    })?;
    let radial = perpendicular(axis).ok_or_else(|| {
        ExactDeleteFaceHealError::ToroidalEnvelopeRebuild("无法构造环面径向轴".to_string())
    })?;
    let normal = radial.cross(axis);
    let tube_center = envelope.torus.center + radial * envelope.torus.major_radius;
    let point = tube_center + radial * envelope.torus.minor_radius;
    let circle = ExactProfileEdge {
        source_name: format!("{source_name}/torus_profile/circle"),
        start: point,
        end: point,
        curve: CurveGeometry::CircularArc {
            center: tube_center,
            normal,
            reference_direction: radial,
            radius: envelope.torus.minor_radius,
            start_angle: 0.0,
            end_angle: core::f32::consts::TAU,
        },
        parameter_range: (0.0, core::f32::consts::TAU),
    };
    let region = ExactProfileRegion {
        source_name: format!("{source_name}/torus_envelope"),
        outer: ExactProfileLoop {
            source_name: format!("{source_name}/torus_profile"),
            edges: alloc::vec![circle],
        },
        holes: alloc::vec::Vec::new(),
    };
    revolve_exact_regions(
        &[region],
        envelope.torus.center,
        radial,
        axis,
        envelope.torus.center,
        axis,
        core::f32::consts::TAU,
        tolerance,
    )
    .map(|result| result.topology)
    .map_err(|error| ExactDeleteFaceHealError::ToroidalEnvelopeRebuild(error.to_string()))
}
