//! 有限圆锥台的解析 B-Rep 构造。

use alloc::format;
use alloc::string::ToString;
use alloc::vec::Vec;

use rcmg_core::XYZ;
use rcmg_topo::CurveGeometry;

use crate::{ExactProfileEdge, ExactProfileLoop, ExactProfileRegion, revolve_exact_regions};

use super::super::axis_geometry::perpendicular;
use super::model::ConeEnvelope;
use crate::exact_face_delete_heal::ExactDeleteFaceHealError;

pub(super) fn build_cone(
    source_name: &str,
    envelope: &ConeEnvelope,
    tolerance: f32,
) -> Result<rcmg_topo::BRepTopology, ExactDeleteFaceHealError> {
    let radial = perpendicular(envelope.axis).ok_or_else(|| {
        ExactDeleteFaceHealError::ConicalEnvelopeRebuild("无法构造圆锥径向轴".to_string())
    })?;
    let tangent = envelope.cone.half_angle.tan();
    let minimum_axis = envelope.cone.apex + envelope.axis * envelope.minimum;
    let maximum_axis = envelope.cone.apex + envelope.axis * envelope.maximum;
    let minimum_outer = minimum_axis + radial * (envelope.minimum * tangent);
    let maximum_outer = maximum_axis + radial * (envelope.maximum * tangent);
    let points = if envelope.minimum <= tolerance {
        alloc::vec![envelope.cone.apex, maximum_outer, maximum_axis]
    } else {
        alloc::vec![minimum_axis, minimum_outer, maximum_outer, maximum_axis]
    };
    let edges = line_loop(source_name, &points);
    let region = ExactProfileRegion {
        source_name: format!("{source_name}/cone_envelope"),
        outer: ExactProfileLoop {
            source_name: format!("{source_name}/cone_profile"),
            edges,
        },
        holes: Vec::new(),
    };
    revolve_exact_regions(
        &[region],
        envelope.cone.apex,
        radial,
        envelope.axis,
        envelope.cone.apex,
        envelope.axis,
        core::f32::consts::TAU,
        tolerance,
    )
    .map(|result| result.topology)
    .map_err(|error| ExactDeleteFaceHealError::ConicalEnvelopeRebuild(error.to_string()))
}

fn line_loop(source_name: &str, points: &[XYZ<f32>]) -> Vec<ExactProfileEdge> {
    (0..points.len())
        .map(|index| {
            let start = points[index];
            let end = points[(index + 1) % points.len()];
            ExactProfileEdge {
                source_name: format!("{source_name}/cone_profile/edge/{index}"),
                start,
                end,
                curve: CurveGeometry::Line { start, end },
                parameter_range: (0.0, 1.0),
            }
        })
        .collect()
}
