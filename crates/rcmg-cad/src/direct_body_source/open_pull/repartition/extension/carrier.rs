//! 纵边只沿原完整Line支撑延长：精确同线资格+原唯一交点/round/native世界残差。
use super::*;
use crate::direct_body_source::planar_lines::{NativeLine, Pinned, Projection};
use crate::exact_planar_pcurve::PlanarCoordinates;
use rcmg_geometry::{
    line_incidence::{LineIncidenceExact, certify_line_incidence_exact_f32},
    line_support_relation::same_line_support_f32,
};

pub(super) fn parameter(
    r: &Request<'_>,
    data: &project::Inputs<'_>,
    old: EdgeId,
    row: &crate::ExtrudedEdgeProvenance,
    plane: PlaneSurface<f32>,
) -> Result<Option<f32>, Error> {
    let t = &r.decoded.topology;
    let e = &t.edges[old.0];
    let tool = &r.extruded.topology;
    let base = *data
        .base
        .get(&row.base_start_vertex)
        .ok_or(Error::InvalidTopology("纵边缺base身份"))?;
    let Some(at) = [e.start_vertex, e.end_vertex]
        .iter()
        .position(|v| *v == base)
    else {
        return Ok(None);
    };
    let moved = tool.vertices[row.top_start_vertex.0].point;
    let CurveGeometry::Line { start, end } = e.curve else {
        return Ok(None);
    };
    let Some(vertical) = row.vertical_start_edge else {
        return Ok(None);
    };
    let CurveGeometry::Line {
        start: tool_start,
        end: tool_end,
    } = tool.edges[vertical.0].curve
    else {
        return Ok(None);
    };
    // 同载体依据两份原Line声明，而非容差内stored端点的临时弦；stored偏差仍逐原世界门审核。
    if !same_line_support_f32([start, end], [tool_start, tool_end])
        .map_err(|_| Error::InvalidTopology("纵边精确支撑资格失败"))?
    {
        return Ok(None);
    }
    let frame =
        PlanarCoordinates::try_new(plane, r.source.tolerance).map_err(Error::PlanarCoordinates)?;
    let uv = |p| frame.project_point(p).map_err(Error::PlanarCoordinates);
    let support = [uv(start)?, uv(end)?];
    let top = &tool.edges[row.top_edge.0];
    let cap = [
        uv(tool.vertices[top.start_vertex.0].point)?,
        uv(tool.vertices[top.end_vertex.0].point)?,
    ];
    let LineIncidenceExact::Point(hit) = certify_line_incidence_exact_f32(support, cap)
        .map_err(|_| partition_error(LineError::UncertifiedJunction))?
    else {
        return Ok(None);
    };
    // 公共证书只授予原完整[0,1]支撑域内的交点；超域本首片不规整，不夹参数。
    let source = FullCarrier {
        plane,
        line: NativeLine {
            support: [start, end],
            range: [0., 1.],
            endpoints: [None, None],
        },
        key: project::Key::Tool(row.top_start_vertex),
        pinned: data
            .pinned(project::Key::Tool(row.top_start_vertex))
            .map_err(partition_error)?,
    };
    let parameter = planar_lines::numeric::support(
        &source,
        0,
        hit.parameter_bounds()[0],
        |range| {
            hit.round_parameter(0, range)
                .map_err(|_| LineError::UncertifiedJunction)
        },
        moved,
        Some(source.key),
        r.source.tolerance,
    )
    .map_err(partition_error)?;
    let range = [e.parameter_range.0, e.parameter_range.1];
    let (fixed, previous) = (f64::from(range[1 - at]), f64::from(range[at]));
    let next = f64::from(parameter);
    if (next - fixed) * (previous - fixed) <= 0. || (next - fixed).abs() <= (previous - fixed).abs()
    {
        return Ok(None);
    }
    Ok(Some(parameter))
}
struct FullCarrier {
    plane: PlaneSurface<f32>,
    line: NativeLine<project::Key>,
    key: project::Key,
    pinned: Pinned,
}
impl Projection for FullCarrier {
    type Key = project::Key;
    fn plane(&self) -> PlaneSurface<f32> {
        self.plane
    }
    fn line(&self, _: usize) -> Result<NativeLine<Self::Key>, LineError> {
        Ok(self.line)
    }
    fn pinned(&self, key: Self::Key) -> Result<Pinned, LineError> {
        if key == self.key {
            Ok(self.pinned)
        } else {
            Err(LineError::UncertifiedJunction)
        }
    }
    fn overlap_allowed(&self, _: usize, _: usize) -> bool {
        false
    }
}

#[cfg(all(test, feature = "std", feature = "serde_json"))]
mod tests;
