//! 同一树的分类结果显式传播数值错误，不把非法查询当作共面。
use super::*;

pub(super) fn point<P, T: FloatScalar>(
    node: Option<&PlaneBspNode<P, T>>,
    point: XYZ<T>,
    tolerance: T,
) -> Result<PlaneRelation, PlaneBspBuildError> {
    let Some(node) = node else {
        return Ok(PlaneRelation::Coplanar);
    };
    let distance = node.plane.distance_to_point(point);
    if !types::finite(distance) {
        return Err(PlaneBspBuildError::NumericalFailure);
    }
    if distance > tolerance {
        node.front
            .as_deref()
            .map_or(Ok(PlaneRelation::Front), |child| {
                self::point(Some(child), point, tolerance)
            })
    } else if distance < T::ZERO - tolerance {
        node.back
            .as_deref()
            .map_or(Ok(PlaneRelation::Back), |child| {
                self::point(Some(child), point, tolerance)
            })
    } else {
        Ok(PlaneRelation::Coplanar)
    }
}

pub(super) fn primitive<P: PlanePartitionPrimitive<T>, T: FloatScalar>(
    node: Option<&PlaneBspNode<P, T>>,
    primitive: &P,
    tolerance: T,
) -> Result<PlaneRelation, PlaneBspBuildError> {
    let Some(node) = node else {
        return Ok(PlaneRelation::Coplanar);
    };
    match primitive.classify_against(&node.plane, tolerance)? {
        PlaneRelation::Front => node
            .front
            .as_deref()
            .map_or(Ok(PlaneRelation::Front), |child| {
                self::primitive(Some(child), primitive, tolerance)
            }),
        PlaneRelation::Back => node
            .back
            .as_deref()
            .map_or(Ok(PlaneRelation::Back), |child| {
                self::primitive(Some(child), primitive, tolerance)
            }),
        relation => Ok(relation),
    }
}
