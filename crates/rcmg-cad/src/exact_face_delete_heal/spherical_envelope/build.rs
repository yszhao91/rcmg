//! 完整球体的解析 B-Rep 构造。

use alloc::format;
use alloc::string::ToString;

use rcmg_core::XYZ;
use rcmg_topo::CurveGeometry;

use crate::{ExactProfileEdge, ExactProfileLoop, ExactProfileRegion, revolve_exact_regions};

use super::super::axis_geometry::perpendicular;
use super::model::SphereEnvelope;
use crate::exact_face_delete_heal::ExactDeleteFaceHealError;

pub(super) fn build_sphere(
    source_name: &str,
    envelope: &SphereEnvelope,
    tolerance: f32,
) -> Result<rcmg_topo::BRepTopology, ExactDeleteFaceHealError> {
    let axis = XYZ::new(0.0, 0.0, 1.0);
    let radial = perpendicular(axis).ok_or_else(|| {
        ExactDeleteFaceHealError::SphericalEnvelopeRebuild("无法构造球体旋转平面".to_string())
    })?;
    let normal = radial.cross(axis);
    let south = envelope.sphere.center - axis * envelope.sphere.radius;
    let north = envelope.sphere.center + axis * envelope.sphere.radius;
    let arc = ExactProfileEdge {
        source_name: format!("{source_name}/sphere_profile/arc"),
        start: south,
        end: north,
        curve: CurveGeometry::CircularArc {
            center: envelope.sphere.center,
            normal,
            reference_direction: radial,
            radius: envelope.sphere.radius,
            start_angle: -core::f32::consts::FRAC_PI_2,
            end_angle: core::f32::consts::FRAC_PI_2,
        },
        parameter_range: (-core::f32::consts::FRAC_PI_2, core::f32::consts::FRAC_PI_2),
    };
    let axis_edge = ExactProfileEdge {
        source_name: format!("{source_name}/sphere_profile/axis"),
        start: north,
        end: south,
        curve: CurveGeometry::Line {
            start: north,
            end: south,
        },
        parameter_range: (0.0, 1.0),
    };
    let region = ExactProfileRegion {
        source_name: format!("{source_name}/sphere_envelope"),
        outer: ExactProfileLoop {
            source_name: format!("{source_name}/sphere_profile"),
            edges: alloc::vec![arc, axis_edge],
        },
        holes: alloc::vec::Vec::new(),
    };
    revolve_exact_regions(
        &[region],
        envelope.sphere.center,
        radial,
        axis,
        envelope.sphere.center,
        axis,
        core::f32::consts::TAU,
        tolerance,
    )
    .map(|result| result.topology)
    .map_err(|error| ExactDeleteFaceHealError::SphericalEnvelopeRebuild(error.to_string()))
}
