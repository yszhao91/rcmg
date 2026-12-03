//! 对所有旧curve保守范围覆盖；候选交由公共三维Line证据，未知Arc关系不当Disjoint。
use super::*;
use rcmg_geometry::{
    AABB,
    line_incidence::{LineIncidence3DExact, certify_line_incidence_3d_exact_f32},
};
use rcmg_topo::CurveGeometry;

pub(super) fn certify(
    decoded: &DecodedDirectBody,
    endpoints: &mut Endpoints,
    budget: Budget,
) -> Result<(), Error> {
    let t = &decoded.topology;
    let pending = CurveGeometry::Line {
        start: endpoints.points[0],
        end: endpoints.points[1],
    };
    let new_bounds = bounds(&pending, (0., 1.), endpoints.points)?;
    let mut affected = 1usize;
    for edge in &t.edges {
        let vertices = [edge.start_vertex, edge.end_vertex];
        let stored = vertices.map(|id| t.vertices[id.0].point);
        if !new_bounds.intersects(&bounds(&edge.curve, edge.parameter_range, stored)?) {
            continue;
        }
        // cold覆盖的O(N)查询额度与实际事件K分开；AABB候选不是touched。
        let CurveGeometry::Line { start, end } = edge.curve else {
            return Err(Error::UnsupportedIntersection);
        };
        // 本片strong XYZ证据限定原stored端点与native carrier真端点完全一致；
        // 有合法残差却非同一离散段的旧Line须原native证书扩展，不能拿stored另造关系。
        if edge.parameter_range != (0., 1.) || stored != [start, end] {
            return Err(Error::UncertifiedJunction);
        }
        match certify_line_incidence_3d_exact_f32(endpoints.points.map(xyz), stored.map(xyz))
            .map_err(|_| Error::UncertifiedJunction)?
        {
            LineIncidence3DExact::Disjoint => {}
            LineIncidence3DExact::Point(point) => {
                let parameters = point.into_parameters();
                let endpoint = |side: usize| {
                    [false, true].into_iter().find(|&end| {
                        parameters[side].compare_endpoint(end) == core::cmp::Ordering::Equal
                    })
                };
                let (Some(new_end), Some(old_end)) = (endpoint(0), endpoint(1)) else {
                    return Err(Error::UnsupportedIntersection);
                };
                let side = usize::from(new_end);
                let vertex = vertices[usize::from(old_end)];
                if endpoints.vertices[side].is_some_and(|id| id != vertex)
                    || endpoints.points[side] != t.vertices[vertex.0].point
                {
                    return Err(Error::UncertifiedJunction);
                }
                endpoints.vertices[side] = Some(vertex);
                affected = affected.checked_add(1).ok_or(Error::Budget)?;
            }
            // 原Plane作用域已委托旧Overlap核；其余空间内部切点/重叠不能跳过或半发布。
            LineIncidence3DExact::Overlap(_) => return Err(Error::UnsupportedIntersection),
        }
    }
    if affected > budget.max_plane_edges || budget.max_arrangement_half_edges < 2 {
        return Err(Error::Budget);
    }
    // 显式Point根也不能坐标吞Key；仅已有同Key端口或确实不在新段上可保留。
    for root in &decoded.roots {
        if let rcmg_topo::ExactTopologyEntity::Vertex(id) = root {
            let p = t.vertices[id.0].point;
            let equal_end = endpoints.points.contains(&p);
            let on_line = equal_end
                || rcmg_geometry::line_support_relation::same_line_support_f32(
                    endpoints.points,
                    [endpoints.points[0], p],
                )
                .map_err(|_| Error::UncertifiedJunction)?;
            if on_line
                && AABB::from_points(&endpoints.points).contains_point(p)
                && !endpoints.vertices.contains(&Some(*id))
            {
                return Err(Error::UncertifiedJunction);
            }
        }
    }
    Ok(())
}
fn bounds(curve: &CurveGeometry, range: (f32, f32), points: [XYZ<f32>; 2]) -> Result<AABB, Error> {
    let (min, max) =
        rcmg_topo::analytic_curve_bounds(curve, range).ok_or(Error::UncertifiedJunction)?;
    // stored端点也在完整覆盖内，不因合法native残差而被AABB漏掉。
    Ok(AABB::from_points(&[min, max, points[0], points[1]]))
}
fn xyz(p: XYZ<f32>) -> [f32; 3] {
    [p.x, p.y, p.z]
}
