//! 有限圆柱的解析 B-Rep 构造。

use alloc::format;
use alloc::string::ToString;
use alloc::vec::Vec;

use rcmg_topo::CurveGeometry;

use crate::{ExactProfileEdge, ExactProfileLoop, ExactProfileRegion, revolve_exact_regions};

use super::super::axis_geometry::perpendicular;
use super::model::CylinderEnvelope;
use crate::exact_face_delete_heal::ExactDeleteFaceHealError;

pub(super) fn build_cylinder(
    source_name: &str,
    envelope: &CylinderEnvelope,
    tolerance: f32,
) -> Result<rcmg_topo::BRepTopology, ExactDeleteFaceHealError> {
    let radial = perpendicular(envelope.axis).ok_or_else(|| {
        ExactDeleteFaceHealError::CylindricalEnvelopeRebuild("无法构造圆柱径向轴".to_string())
    })?;
    let origin = envelope.cylinder.origin;
    let p0 = origin + envelope.axis * envelope.minimum;
    let p1 = p0 + radial * envelope.cylinder.radius;
    let p3 = origin + envelope.axis * envelope.maximum;
    let p2 = p3 + radial * envelope.cylinder.radius;
    let points = [p0, p1, p2, p3];
    let edges = (0..4)
        .map(|index| {
            let start = points[index];
            let end = points[(index + 1) % 4];
            ExactProfileEdge {
                source_name: format!("{source_name}/cylinder_profile/edge/{index}"),
                start,
                end,
                curve: CurveGeometry::Line { start, end },
                parameter_range: (0.0, 1.0),
            }
        })
        .collect();
    let region = ExactProfileRegion {
        source_name: format!("{source_name}/cylinder_envelope"),
        outer: ExactProfileLoop {
            source_name: format!("{source_name}/cylinder_profile"),
            edges,
        },
        holes: Vec::new(),
    };
    revolve_exact_regions(
        &[region],
        origin,
        radial,
        envelope.axis,
        origin,
        envelope.axis,
        core::f32::consts::TAU,
        tolerance,
    )
    .map(|result| result.topology)
    .map_err(|error| ExactDeleteFaceHealError::CylindricalEnvelopeRebuild(error.to_string()))
}
