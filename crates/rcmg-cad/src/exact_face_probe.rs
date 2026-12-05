//! 基于 p-curve 参数面域的解析面内部探针与外向法线。

use core::fmt;
use rcmg_core::XYZ;
use rcmg_topo::{
    BRepTopology, FaceId, FaceOrientation, PCurveDomainError, PCurveDomainOptions, SurfaceGeometry,
    TessellatedParameterFace,
};

use crate::AnalyticFacePreparationCache;
use rcmg_topo::diagnostics::{ExactCurveKind, ExactSurfaceKind, curve_kind, surface_kind};

#[cfg(test)]
mod tests;

/// 一张解析面内部的稳定探针。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactFaceProbe {
    /// 面 ID。
    pub face_id: FaceId,
    /// 严格位于修剪面域内部的参数点。
    pub uv: [f32; 2],
    /// 参数点对应的三维位置。
    pub point: XYZ<f32>,
    /// 考虑面方向后的单位外向法线。
    pub outward_normal: XYZ<f32>,
}

/// 解析面探针构造错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceProbeError {
    /// 面引用失效。
    InvalidFace,
    /// p-curve 参数面域构造失败。
    ParameterDomain(PCurveDomainError),
    /// 无法在面域中找到严格内部点。
    MissingInteriorPoint {
        /// 外环离散点数量。
        outer_point_count: usize,
        /// 内环数量。
        hole_count: usize,
        /// 外环有向面积的 IEEE 754 位模式。
        signed_area_bits: u32,
        /// 参数包围盒 `[min_u, min_v, max_u, max_v]` 的 IEEE 754 位模式。
        bounds_bits: [u32; 4],
        /// 外环前四个有序点的 IEEE 754 位模式。
        sample_points_bits: [[u32; 2]; 4],
        /// `sample_points_bits` 中有效的点数。
        sample_point_count: usize,
        /// 外环面积是否完全落在输入坐标的浮点舍入上界内。
        roundoff_degenerate: bool,
        /// 原始修剪面的曲面类型。
        surface_kind: ExactSurfaceKind,
        /// 曲线拉伸面的母线类型。
        profile_kind: Option<ExactCurveKind>,
    },
    /// 当前曲面类型没有解析探针实现。
    UnsupportedSurface,
    /// 曲面法向退化。
    DegenerateNormal,
}

impl fmt::Display for FaceProbeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFace => formatter.write_str("解析面探针引用了不存在的面"),
            Self::ParameterDomain(error) => write!(formatter, "解析面参数域无效: {error}"),
            Self::MissingInteriorPoint {
                outer_point_count,
                hole_count,
                signed_area_bits,
                bounds_bits,
                sample_points_bits,
                sample_point_count,
                roundoff_degenerate,
                surface_kind,
                profile_kind,
            } => {
                let samples = sample_points_bits.map(|point| point.map(f32::from_bits));
                write!(
                    formatter,
                    "解析面域中找不到严格内部探针: 曲面={surface_kind:?}, 母线={profile_kind:?}, 外环点数={outer_point_count}, 孔数={hole_count}, 有向面积={}, 参数包围盒=[{}, {}, {}, {}], 有序点样本={:?}, 舍入退化={roundoff_degenerate}",
                    f32::from_bits(*signed_area_bits),
                    f32::from_bits(bounds_bits[0]),
                    f32::from_bits(bounds_bits[1]),
                    f32::from_bits(bounds_bits[2]),
                    f32::from_bits(bounds_bits[3]),
                    &samples[..(*sample_point_count).min(samples.len())],
                )
            }
            Self::UnsupportedSurface => formatter.write_str("当前曲面类型没有解析探针实现"),
            Self::DegenerateNormal => formatter.write_str("解析面探针法向退化"),
        }
    }
}

impl FaceProbeError {
    /// 面域是否已退化到当前 `f32` 参数坐标无法表达的零测度片段。
    pub fn is_roundoff_degenerate(self) -> bool {
        matches!(
            self,
            Self::MissingInteriorPoint {
                roundoff_degenerate: true,
                ..
            }
        )
    }
}

/// 构造平面、圆柱、圆锥、球面或环面修剪面的内部探针。
pub fn probe_analytic_face(
    topology: &BRepTopology,
    face_id: FaceId,
    options: PCurveDomainOptions,
) -> Result<ExactFaceProbe, FaceProbeError> {
    let mut cache = AnalyticFacePreparationCache::default();
    probe_analytic_face_with_cache(topology, face_id, options, &mut cache)
}

/// 使用共享准备缓存构造解析面内部探针。
pub fn probe_analytic_face_with_cache(
    topology: &BRepTopology,
    face_id: FaceId,
    options: PCurveDomainOptions,
    cache: &mut AnalyticFacePreparationCache,
) -> Result<ExactFaceProbe, FaceProbeError> {
    let face = topology
        .faces
        .get(face_id.0)
        .ok_or(FaceProbeError::InvalidFace)?;
    let domain = match cache.prepare_domain(topology, face_id, options) {
        Ok(domain) => domain,
        Err(error) => {
            #[cfg(feature = "std")]
            trace_parameter_domain_failure(topology, face_id);
            return Err(FaceProbeError::ParameterDomain(error));
        }
    };
    probe_analytic_face_from_domain(face_id, face, &domain)
}

#[cfg(feature = "std")]
fn trace_parameter_domain_failure(topology: &BRepTopology, face_id: FaceId) {
    if !crate::exact_boolean_trace::enabled() {
        return;
    }
    let Some(face) = topology.faces.get(face_id.0) else {
        return;
    };
    for loop_id in [face.outer_loop]
        .into_iter()
        .chain(face.inner_loops.iter().copied())
    {
        let Some(loop_item) = topology.loops.get(loop_id.0) else {
            continue;
        };
        for (edge_index, occurrence) in loop_item.edges.iter().enumerate() {
            let Some(pcurve) = topology.pcurves.iter().find(|pcurve| {
                pcurve.face_id == face_id
                    && pcurve.loop_id == loop_id
                    && pcurve.edge_index == edge_index
            }) else {
                continue;
            };
            let reversed = occurrence.orientation == rcmg_topo::EdgeOrientation::Reversed;
            let range = if reversed {
                (pcurve.parameter_range.1, pcurve.parameter_range.0)
            } else {
                pcurve.parameter_range
            };
            let start = pcurve.curve.evaluate(range.0).ok();
            let end = pcurve.curve.evaluate(range.1).ok();
            let (kind, deviation) = match &pcurve.curve {
                rcmg_topo::ParametricCurve2D::Line { .. } => ("line", None),
                rcmg_topo::ParametricCurve2D::CircularArc { .. } => ("circle", None),
                rcmg_topo::ParametricCurve2D::EllipseArc { .. } => ("ellipse", None),
                rcmg_topo::ParametricCurve2D::Nurbs { .. } => ("nurbs", None),
                rcmg_topo::ParametricCurve2D::AdaptivePolyline { max_deviation, .. } => {
                    ("polyline", Some(*max_deviation))
                }
            };
            eprintln!(
                "RCMG invalid face pcurve: face={face_id:?}, loop={loop_id:?}, segment={edge_index}, edge={:?}, kind={kind}, reversed={reversed}, range={range:?}, start={start:?}, end={end:?}, deviation={deviation:?}",
                occurrence.edge_id,
            );
        }
    }
}

pub(crate) fn probe_analytic_face_from_domain(
    face_id: FaceId,
    face: &rcmg_topo::BRepFace,
    domain: &TessellatedParameterFace,
) -> Result<ExactFaceProbe, FaceProbeError> {
    let uv = domain
        .interior_point()
        .ok_or_else(|| missing_interior_point_error(domain, &face.surface))?;
    let (point, mut normal) = evaluate(&face.surface, uv)?;
    if face.orientation == FaceOrientation::Reversed {
        normal *= -1.0;
    }
    let length = normal.length();
    if !length.is_finite() || length <= 1.0e-8 {
        return Err(FaceProbeError::DegenerateNormal);
    }
    Ok(ExactFaceProbe {
        face_id,
        uv,
        point,
        outward_normal: normal / length,
    })
}

fn missing_interior_point_error(
    domain: &TessellatedParameterFace,
    surface: &SurfaceGeometry,
) -> FaceProbeError {
    let points = domain.outer_points();
    let mut signed_area = 0.0_f32;
    let mut bounds = [
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    ];
    let mut sample_points_bits = [[0_u32; 2]; 4];
    for (index, point) in points.iter().copied().enumerate() {
        let next = points[(index + 1) % points.len()];
        signed_area += point[0] * next[1] - next[0] * point[1];
        bounds[0] = bounds[0].min(point[0]);
        bounds[1] = bounds[1].min(point[1]);
        bounds[2] = bounds[2].max(point[0]);
        bounds[3] = bounds[3].max(point[1]);
        if let Some(sample) = sample_points_bits.get_mut(index) {
            *sample = point.map(f32::to_bits);
        }
    }
    FaceProbeError::MissingInteriorPoint {
        outer_point_count: points.len(),
        hole_count: domain.hole_points().count(),
        signed_area_bits: (signed_area * 0.5).to_bits(),
        bounds_bits: bounds.map(f32::to_bits),
        sample_points_bits,
        sample_point_count: points.len().min(sample_points_bits.len()),
        roundoff_degenerate: roundoff_degenerate_polygon(points),
        surface_kind: surface_kind(surface),
        profile_kind: match surface {
            SurfaceGeometry::CurveExtrusion { profile, .. } => Some(curve_kind(profile)),
            _ => None,
        },
    }
}

pub(crate) fn roundoff_degenerate_polygon(points: &[[f32; 2]]) -> bool {
    if points.len() < 3 {
        return true;
    }
    let mut twice_area = 0.0_f64;
    let mut perimeter = 0.0_f64;
    let mut coordinate_roundoff = 0.0_f64;
    for (index, point) in points.iter().copied().enumerate() {
        let next = points[(index + 1) % points.len()];
        twice_area +=
            f64::from(point[0]) * f64::from(next[1]) - f64::from(next[0]) * f64::from(point[1]);
        perimeter += f64::from((next[0] - point[0]).hypot(next[1] - point[1]));
        coordinate_roundoff = coordinate_roundoff
            .max(f64::from(coordinate_ulp(point[0])))
            .max(f64::from(coordinate_ulp(point[1])));
    }
    let area = twice_area.abs() * 0.5;
    area <= perimeter * coordinate_roundoff * 4.0
}

fn coordinate_ulp(value: f32) -> f32 {
    (value.next_up() - value)
        .abs()
        .max((value - value.next_down()).abs())
        .max(f32::MIN_POSITIVE)
}

fn evaluate(
    surface: &SurfaceGeometry,
    uv: [f32; 2],
) -> Result<(XYZ<f32>, XYZ<f32>), FaceProbeError> {
    let frame = crate::exact_surface_differential::evaluate_surface_differential(
        surface,
        uv,
        crate::exact_surface_differential::ExactSurfaceDifferentialOptions::default(),
    )
    .map_err(|_| FaceProbeError::UnsupportedSurface)?;
    Ok((frame.point, frame.normal))
}
