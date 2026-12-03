//! 原简单多孔环的资格路由；CDT、域传播与几何谓词均复用已有Owner。
use super::control::{PolygonWorkError, charge};
use super::{PlanarPolygonVertex, PolygonTriangulationError, map_winding_error};
use crate::constrained::{
    self, ConstraintExclusion, ConstraintRoute, PlanarConstraint, PlanarConstraintError,
    PlanarConstraintLimits, PlanarConstraintWorkError,
};
use alloc::vec::Vec;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CdtExclusion {
    NoHoles,
    RepeatedPoint,
    CoordinateRange,
    NonAtomicConstraint,
    CrossingConstraint,
    BoundaryContact,
    HoleOutside,
    NestedHoles,
}

#[derive(Debug, PartialEq)]
pub(super) enum CdtRoute<T> {
    Accepted(T),
    NotApplicable(CdtExclusion),
}

/// 输入已由原oriented准入/定向，外CCW、孔CW；不复制规范化或更改原payload。
/// 资格不适用保留全部原输入与已消耗工作；任何执行失败都不得触发耳切重试。
pub(super) fn try_triangulate<T: Clone, E>(
    outer: &[PlanarPolygonVertex<T>],
    holes: &[Vec<PlanarPolygonVertex<T>>],
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<CdtRoute<Vec<[T; 3]>>, PolygonWorkError<E>> {
    if holes.is_empty() {
        return Ok(CdtRoute::NotApplicable(CdtExclusion::NoHoles));
    }
    if outer.len() < 3 || holes.iter().any(|hole| hole.len() < 3) {
        return Err(PolygonTriangulationError::DegenerateLoop.into());
    }
    let _trace = rcmg_core::diagnostics::stage("mesh-polygon-cdt");
    let count = holes
        .iter()
        .try_fold(outer.len(), |n, h| n.checked_add(h.len()))
        .ok_or(PolygonTriangulationError::Constrained(
            PlanarConstraintError::Capacity,
        ))?;
    if count > u32::MAX as usize {
        return Err(PolygonTriangulationError::Constrained(PlanarConstraintError::Capacity).into());
    }
    let limits = PlanarConstraintLimits {
        max_vertices: count,
        max_constraints: count,
        max_triangles: count
            .checked_mul(2)
            .ok_or(PolygonTriangulationError::Constrained(
                PlanarConstraintError::Capacity,
            ))?,
    };
    let mut sources = Vec::new();
    let mut points = Vec::new();
    let mut constraints = Vec::new();
    // 三个n规模暂存各自在预留前预付工作预算；这不是分配器字节额度。
    charge(work, count)?;
    reserve(&mut sources, count)?;
    charge(work, count)?;
    reserve(&mut points, count)?;
    charge(work, count)?;
    reserve(&mut constraints, count)?;
    for ring in core::iter::once(outer).chain(holes.iter().map(Vec::as_slice)) {
        let first = sources.len();
        for (at, vertex) in ring.iter().enumerate() {
            charge(work, 1)?;
            sources.push(vertex);
            points.push(vertex.point);
            constraints.push(PlanarConstraint {
                vertices: [first + at, first + (at + 1) % ring.len()],
                // 定向后的每条边均为左材料、右外部/孔；不靠三角中心采样猜域。
                regions: Some([Some(()), None]),
            });
        }
    }
    let prepare_trace = rcmg_core::diagnostics::stage("mesh-polygon-cdt-prepare");
    let prepared = match constrained::prepare_polygon(&points, &constraints, limits, work)
        .map_err(map_constraint_error)?
    {
        ConstraintRoute::Ready(prepared) => prepared,
        ConstraintRoute::NotApplicable(reason) => {
            return Ok(CdtRoute::NotApplicable(match reason {
                ConstraintExclusion::RepeatedPoint => CdtExclusion::RepeatedPoint,
                ConstraintExclusion::CoordinateRange => CdtExclusion::CoordinateRange,
                ConstraintExclusion::NonAtomicConstraint => CdtExclusion::NonAtomicConstraint,
                ConstraintExclusion::CrossingConstraint => CdtExclusion::CrossingConstraint,
            }));
        }
    };
    drop(prepare_trace);
    // 原约束遍历已证无穿越/内部顶点；此时每孔代表点才可证明整个简单环的包含关系。
    let domain_trace = rcmg_core::diagnostics::stage("mesh-polygon-cdt-qualification");
    if let Some(reason) = domain_qualification(outer, holes, work)? {
        return Ok(CdtRoute::NotApplicable(reason));
    }
    drop(domain_trace);
    let collect_trace = rcmg_core::diagnostics::stage("mesh-polygon-cdt-material");
    let triangles =
        constrained::finish_polygon(prepared, limits, work).map_err(map_constraint_error)?;
    drop(collect_trace);
    let mut output = Vec::new();
    charge(work, triangles.len())?;
    reserve(&mut output, triangles.len())?;
    for triangle in triangles {
        charge(work, 3)?;
        if triangle
            .vertices
            .iter()
            .any(|index| *index >= sources.len())
        {
            return Err(PolygonTriangulationError::Constrained(
                PlanarConstraintError::InvalidVertex,
            )
            .into());
        }
        output.push(
            triangle
                .vertices
                .map(|index| sources[index].payload.clone()),
        );
    }
    Ok(CdtRoute::Accepted(output))
}

/// O(hN)包含检查；这不是边界简单性证书，必须与原CDT完整约束遍历联合使用。
fn domain_qualification<T, E>(
    outer: &[PlanarPolygonVertex<T>],
    holes: &[Vec<PlanarPolygonVertex<T>>],
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Option<CdtExclusion>, PolygonWorkError<E>> {
    for (index, hole) in holes.iter().enumerate() {
        let point = hole[0].point;
        let relation = winding(point, outer, work)?;
        if relation.boundary {
            return Ok(Some(CdtExclusion::BoundaryContact));
        }
        if relation.count == 0 {
            return Ok(Some(CdtExclusion::HoleOutside));
        }
        for (other_index, other) in holes.iter().enumerate() {
            if index == other_index {
                continue;
            }
            let relation = winding(point, other, work)?;
            if relation.boundary {
                return Ok(Some(CdtExclusion::BoundaryContact));
            }
            if relation.count != 0 {
                return Ok(Some(CdtExclusion::NestedHoles));
            }
        }
    }
    Ok(None)
}

fn winding<T, E>(
    point: [f64; 2],
    ring: &[PlanarPolygonVertex<T>],
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<rcmg_geometry::SignedWinding, PolygonWorkError<E>> {
    charge(work, ring.len())?;
    rcmg_geometry::winding_number(point, ring.iter().map(|vertex| vertex.point))
        .map_err(|error| PolygonWorkError::Geometry(map_winding_error(error)))
}

fn reserve<T, E>(items: &mut Vec<T>, count: usize) -> Result<(), PolygonWorkError<E>> {
    items.try_reserve_exact(count).map_err(|_| {
        PolygonTriangulationError::Constrained(PlanarConstraintError::Allocation).into()
    })
}

pub(super) fn map_constraint_error<E>(error: PlanarConstraintWorkError<E>) -> PolygonWorkError<E> {
    match error {
        PlanarConstraintWorkError::Stopped(cause) => PolygonWorkError::Stopped(cause),
        PlanarConstraintWorkError::Geometry(reason) => {
            PolygonWorkError::Geometry(PolygonTriangulationError::Constrained(reason))
        }
    }
}

#[cfg(test)]
#[path = "cdt_tests.rs"]
mod tests;
