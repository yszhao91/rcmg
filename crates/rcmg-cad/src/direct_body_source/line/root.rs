//! 显式native工作平面接续；Root和真实Face选择同一线网核，不造占位面。
use super::super::{
    DecodedDirectBody, DirectBodyElementKind, DirectBodyPlane, DirectBodySource,
    DirectBodySourceError as SourceError, identity,
};
use super::{
    DirectBodyLineBudget as Budget, DirectBodyLineEditResult, DirectBodyLineError as Error,
    arrangement,
    input::{self, Prepared},
    junctions, materialize,
};
use crate::exact_planar_pcurve::PlanarCoordinates;
use alloc::{string::String, vec::Vec};
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{CurveGeometry, EdgeId, ExactTopologyEntity};

/// Root Line只接收显式native平面与两点；旧端点身份须来自同源真实选择。
pub struct DirectBodyRootLineRequest<'a> {
    /// 源局部工作平面，不写入散线source或生成占位Face。
    pub plane: DirectBodyPlane,
    /// 原生平面起点UV。
    pub start: [f32; 2],
    /// 原生平面终点UV。
    pub end: [f32; 2],
    /// 按start/end顺序的确切旧Vertex ID；None不授权近点身份归一。
    pub endpoint_vertices: [Option<&'a str>; 2],
}

struct Context {
    decoded: DecodedDirectBody,
    plane: PlaneSurface<f32>,
    coordinates: PlanarCoordinates,
    loose: Vec<EdgeId>,
    parameter_tolerance: f32,
}

impl Context {
    fn new(
        source: &DirectBodySource,
        plane: DirectBodyPlane,
        budget: Budget,
    ) -> Result<Self, Error> {
        input::check_source_budget(source, budget)?;
        let decoded = source.to_brep()?;
        let topology = &decoded.topology;
        if !topology.faces.is_empty()
            || !topology.loops.is_empty()
            || !topology.shells.is_empty()
            || !topology.solids.is_empty()
        {
            return Err(Error::UnsupportedSource);
        }
        let plane = PlaneSurface {
            origin: XYZ::new(plane.origin[0], plane.origin[1], plane.origin[2]),
            u_axis: XYZ::new(plane.u_axis[0], plane.u_axis[1], plane.u_axis[2]),
            v_axis: XYZ::new(plane.v_axis[0], plane.v_axis[1], plane.v_axis[2]),
        };
        let coordinates = PlanarCoordinates::try_new(plane, source.tolerance)
            .map_err(SourceError::PlanarCoordinates)?;
        let parameter_tolerance = coordinates
            .parameter_tolerance()
            .map_err(SourceError::PlanarCoordinates)?;
        let mut loose = Vec::new();
        for root in &decoded.roots {
            match root {
                ExactTopologyEntity::Edge(id)
                    if matches!(topology.edges[id.0].curve, CurveGeometry::Line { .. }) =>
                {
                    loose.push(*id)
                }
                // 混合Point保留原数据，不把未显示Point当作新的吸附候选。
                ExactTopologyEntity::Vertex(_) => {}
                _ => return Err(Error::UnsupportedSource),
            }
        }
        if (loose.is_empty() && !topology.vertices.is_empty())
            || loose.len() > budget.max_plane_edges.min(64)
        {
            return Err(if loose.is_empty() {
                Error::UnsupportedSource
            } else {
                Error::Budget
            });
        }
        Ok(Self {
            decoded,
            plane,
            coordinates,
            loose,
            parameter_tolerance,
        })
    }

    fn inputs(
        &self,
        tolerance: f32,
        mut check: impl FnMut([XYZ<f32>; 2]) -> Result<(), Error>,
    ) -> Result<
        Vec<
            rcmg_topo::planar_arrangement::PlanarCurveInput<
                usize,
                crate::constraints::ParametricCurve,
            >,
        >,
        Error,
    > {
        self.loose
            .iter()
            .map(|&id| {
                input::edge_input(&self.decoded, &self.coordinates, id, tolerance, &mut check)
            })
            .collect()
    }

    fn point(&self, uv: [f32; 2], vertex: Option<&str>) -> Result<XYZ<f32>, Error> {
        let Some(vertex) = vertex else {
            return Ok(self.plane.origin + self.plane.u_axis * uv[0] + self.plane.v_axis * uv[1]);
        };
        let at = self
            .decoded
            .index
            .get(vertex)
            .filter(|at| at.kind == DirectBodyElementKind::Vertex)
            .ok_or(Error::UncertifiedJunction)?
            .index;
        let point = self
            .decoded
            .topology
            .vertices
            .get(at)
            .ok_or(Error::UncertifiedJunction)?
            .point;
        if !self.loose.iter().any(|id| {
            let edge = &self.decoded.topology.edges[id.0];
            edge.start_vertex.0 == at || edge.end_vertex.0 == at
        }) || self
            .coordinates
            .project_point(point)
            .map_err(SourceError::PlanarCoordinates)?
            != uv
        {
            return Err(Error::UncertifiedJunction);
        }
        Ok(point)
    }
}

impl DirectBodySource {
    /// 检查显式native Plane相关线网；与提交共用同Scope及原投影/排列准入。
    /// 不保证任意新笔可发布：新点段、重复、T/X与新闭区仍由原执行预算/证书审核。
    pub fn check_planar_root_line_context(
        &self,
        plane: DirectBodyPlane,
        budget: Budget,
    ) -> Result<(), Error> {
        let read_budget = Budget {
            max_source_elements: budget.max_source_elements,
            ..Default::default()
        };
        self.planar_root_line_scope(plane, read_budget).map(|_| ())
    }
}

/// 在显式native工作Plane组中插入一笔；空源/开放线/已有Face共用同一Region核。
/// 开放线只添加真实V/E，新闭圈使用原V/E产生真实Face，旧void不被无关笔画自动填满。
/// 同源其它Plane/原生几何保持原根；当前native框/曲线边界未获证时明确拒绝。
/// 可预知拒绝先于persistent ID申请；原Face/实例权限和历史仍由原Provider/宿主管理。
pub fn insert_planar_root_line(
    source: &DirectBodySource,
    request: DirectBodyRootLineRequest<'_>,
    budget: Budget,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodyLineEditResult, Error> {
    let DirectBodyRootLineRequest {
        plane,
        start,
        end,
        endpoint_vertices,
    } = request;
    match super::regions::Scope::root(source, plane, budget) {
        Ok(scope) => {
            return super::regions::insert(
                source,
                scope,
                [start, end],
                endpoint_vertices,
                budget,
                allocator,
            );
        }
        Err(Error::UnsupportedSource) => {}
        Err(error) => return Err(error),
    }

    if [start, end].into_iter().flatten().any(|v| !v.is_finite()) {
        return Err(Error::NonFiniteInput);
    }
    let context = Context::new(source, plane, budget)?;
    let points = [
        context.point(start, endpoint_vertices[0])?,
        context.point(end, endpoint_vertices[1])?,
    ];
    if points
        .iter()
        .any(|p| !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite())
    {
        return Err(Error::NonFiniteInput);
    }
    input::certify_length(points, source.tolerance)?;
    let uv = points.map(|p| {
        context
            .coordinates
            .project_point(p)
            .map_err(SourceError::PlanarCoordinates)
    });
    let [a, b] = uv;
    let uv = [a?, b?];
    let inputs = context.inputs(source.tolerance, |old| {
        input::certify_endpoint_separation(old, points, source.tolerance)
    })?;
    let prepared = Prepared {
        decoded: context.decoded,
        face_domain: None,
        plane: context.plane,
        inputs,
        loose: context.loose,
        points,
        uv,
        parameter_tolerance: context.parameter_tolerance,
        native_curves: None,
    };
    if prepared.is_duplicate() {
        return Ok(DirectBodyLineEditResult::NoOp);
    }
    input::check_insertion_budget(prepared.loose.len(), budget)?;
    let plan = arrangement::plan(&prepared, budget)?;
    let mut preserved = identity::old_slots(source)?;
    let change = if plan.network {
        junctions::apply(source, prepared, plan, budget, &mut preserved, allocator)?
    } else {
        materialize::apply(source, prepared, plan, budget, &mut preserved, allocator)?
    };
    Ok(DirectBodyLineEditResult::Changed(alloc::boxed::Box::new(
        change,
    )))
}
