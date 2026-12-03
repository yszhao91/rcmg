//! 三维拐角局部坐标框架。

use rcmg_core::{RcmgError, Result, XYZ};

const EDGE_EPSILON: f32 = 1.0e-6;

pub(super) struct CornerFrame {
    pub(super) previous: XYZ<f32>,
    pub(super) corner: XYZ<f32>,
    pub(super) next: XYZ<f32>,
    pub(super) incoming: XYZ<f32>,
    pub(super) outgoing: XYZ<f32>,
    pub(super) incoming_length: f32,
    pub(super) outgoing_length: f32,
    pub(super) plane_normal: XYZ<f32>,
}

impl CornerFrame {
    pub(super) fn new(
        previous: XYZ<f32>,
        corner: XYZ<f32>,
        next: XYZ<f32>,
    ) -> Result<Self> {
        if !is_finite(previous) || !is_finite(corner) || !is_finite(next) {
            return Err(invalid_geometry("倒角角点包含非有限坐标"));
        }
        let incoming_edge = corner - previous;
        let outgoing_edge = next - corner;
        let incoming_length = length(incoming_edge);
        let outgoing_length = length(outgoing_edge);
        if incoming_length <= EDGE_EPSILON || outgoing_length <= EDGE_EPSILON {
            return Err(invalid_geometry("倒角角点包含退化边"));
        }
        let incoming = incoming_edge * (1.0 / incoming_length);
        let outgoing = outgoing_edge * (1.0 / outgoing_length);
        let plane_normal = normalize(cross(incoming, outgoing))
            .ok_or_else(|| invalid_geometry("共线边无法定义倒角平面"))?;
        Ok(Self {
            previous,
            corner,
            next,
            incoming,
            outgoing,
            incoming_length,
            outgoing_length,
            plane_normal,
        })
    }
}

pub(super) fn dot(a: XYZ<f32>, b: XYZ<f32>) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

pub(super) fn cross(a: XYZ<f32>, b: XYZ<f32>) -> XYZ<f32> {
    XYZ::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

pub(super) fn length(vector: XYZ<f32>) -> f32 {
    dot(vector, vector).sqrt()
}

pub(super) fn normalize(vector: XYZ<f32>) -> Option<XYZ<f32>> {
    let norm = length(vector);
    (norm > EDGE_EPSILON).then(|| vector * (1.0 / norm))
}

fn is_finite(point: XYZ<f32>) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

fn invalid_geometry(message: &str) -> RcmgError {
    RcmgError::InvalidGeometry(message.into())
}
