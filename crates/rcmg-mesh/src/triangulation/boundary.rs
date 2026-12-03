//! 离散边界的静态准入；不替代解析Face面积/相交或来源身份证书。
use super::{PlanarPolygonVertex, PolygonTriangulationError as Error};
use rcmg_core::XYZ;
use rcmg_geometry::point_distance::{PointDistanceRelation, classify_point_distance_f32};
use rcmg_geometry::{LineAreaError, oriented_line_area_exact_f32};

mod sealed {
    pub trait Sealed {}
}

/// 封闭的边界准入策略；规范化/孔桥/耳切和工作账本共用原正文。
pub trait PolygonBoundaryPolicy: sealed::Sealed {
    /// 仅接受精确扩宽的有限f32坐标，并对所给离散边界使用非零/精确身份。
    const CERTIFIED_F32: bool;
}

/// 旧公共入口的距离/面积容差合同，保持原f64输入和度量语义。
#[derive(Debug, Clone, Copy, Default)]
pub struct MetricBoundary;
impl sealed::Sealed for MetricBoundary {}
impl PolygonBoundaryPolicy for MetricBoundary {
    const CERTIFIED_F32: bool = false;
}

/// 所给有限f32离散边界的严格非零合同，不认证真实有理交点或解析Face面积。
/// 不改写原f64坐标/payload；有限但不能精确转回f32的输入明确拒绝。
#[derive(Debug, Clone, Copy, Default)]
pub struct CertifiedF32Boundary;
impl sealed::Sealed for CertifiedF32Boundary {}
impl PolygonBoundaryPolicy for CertifiedF32Boundary {
    const CERTIFIED_F32: bool = true;
}

pub(super) fn validate_point<P: PolygonBoundaryPolicy>(point: [f64; 2]) -> Result<(), Error> {
    if point.into_iter().any(|value| !value.is_finite()) {
        return Err(Error::NonFiniteInput);
    }
    if P::CERTIFIED_F32
        && point
            .into_iter()
            .any(|value| f64::from(value as f32) != value)
    {
        return Err(Error::NumericalFailure);
    }
    Ok(())
}

pub(super) fn edge_is_degenerate(a: [f64; 2], b: [f64; 2]) -> Result<bool, Error> {
    // 原逐点准入已证明精确f32；这里只投影给统一点距核，不做另一套距离算法。
    let point = |p: [f64; 2]| XYZ::new(p[0] as f32, p[1] as f32, 0.);
    match classify_point_distance_f32(point(a), point(b), 0.) {
        Ok(PointDistanceRelation::Within) => Ok(true),
        Ok(PointDistanceRelation::Outside) => Ok(false),
        _ => Err(Error::NumericalFailure),
    }
}

pub(super) fn represented_area_sign<T>(points: &[PlanarPolygonVertex<T>]) -> Result<i8, Error> {
    // 仅对已准入的原离散坐标闭边界求符号；不替Topo的true interval/165报告。
    let xy = |p: [f64; 2]| p.map(|value| value as f32);
    oriented_line_area_exact_f32((0..points.len()).map(|at| {
        (
            xy(points[at].point),
            xy(points[(at + 1) % points.len()].point),
        )
    }))
    .map(|area| area.sign())
    .map_err(|error| match error {
        LineAreaError::NonFiniteInput => Error::NonFiniteInput,
        LineAreaError::NumericRange => Error::NumericalFailure,
    })
}

#[cfg(test)]
mod tests;
