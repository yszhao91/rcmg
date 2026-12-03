//! 作者表/根/面准入与中性数据投影；不实现求交或坐标逆基。
use super::super::{DecodedDirectBody, DirectBodySource, DirectBodySourceError as SourceError};
use super::context::Context;
use super::{DirectBodyLineBudget as Budget, DirectBodyLineError as Error};
use crate::constraints::ParametricCurve;
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_geometry::point_distance::{PointDistanceRelation, classify_point_distance_f32};
use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    EdgeId, ExactParameterFaceDomain, FaceId, PCurveDomainOptions,
    planar_arrangement::PlanarCurveInput,
};

#[path = "input/edge.rs"]
mod edge;
pub(super) use edge::{project as edge_input, with_parameters as native_edge_input};
mod length;
pub(super) use length::LineLengthPolicy;
#[path = "input/budget.rs"]
mod budget;
pub(super) use budget::{check_output_budget, check_source_budget};

pub(super) struct FaceDomain {
    pub face: FaceId,
    pub domain: ExactParameterFaceDomain,
    pub domain_options: PCurveDomainOptions,
}

pub(super) struct Prepared {
    pub decoded: DecodedDirectBody,
    pub face_domain: Option<FaceDomain>,
    pub plane: PlaneSurface<f32>,
    pub inputs: Vec<PlanarCurveInput<usize, ParametricCurve>>,
    pub loose: Vec<EdgeId>,
    pub points: [XYZ<f32>; 2],
    pub uv: [[f32; 2]; 2],
    pub parameter_tolerance: f32,
    pub native_curves: Option<alloc::collections::BTreeMap<EdgeId, rcmg_topo::ParametricCurve2D>>,
}

impl Prepared {
    pub(super) fn is_duplicate(&self) -> bool {
        duplicate(&self.decoded, &self.loose, self.points)
    }
}

pub(super) fn prepare(
    source: &DirectBodySource,
    face_id: &str,
    uv: [[f32; 2]; 2],
    budget: Budget,
) -> Result<Prepared, Error> {
    check_source_budget(source, budget)?;
    if uv.into_iter().flatten().any(|n| !n.is_finite()) {
        return Err(Error::NonFiniteInput);
    }
    let context = Context::from_budget_checked_source(source, face_id)?;
    let points = uv
        .map(|p| context.plane.origin + context.plane.u_axis * p[0] + context.plane.v_axis * p[1]);
    if points
        .iter()
        .any(|p| [p.x, p.y, p.z].into_iter().any(|x| !x.is_finite()))
    {
        return Err(Error::NonFiniteInput);
    }
    certify_length(points, source.tolerance)?;
    let represented = [context.project(points[0])?, context.project(points[1])?];
    if !context.contains(represented) {
        return Err(SourceError::BoundaryCrossing.into());
    }
    let inputs = context.loose_inputs(source.tolerance, |pair| {
        certify_endpoint_separation(pair, points, source.tolerance)
    })?;
    let Context {
        decoded,
        face,
        plane,
        domain,
        domain_options,
        loose,
        parameter_tolerance,
        ..
    } = context;
    Ok(Prepared {
        decoded,
        face_domain: Some(FaceDomain {
            face,
            domain,
            domain_options,
        }),
        plane,
        inputs,
        loose,
        points,
        uv: represented,
        parameter_tolerance,
        native_curves: None,
    })
}

impl DirectBodySource {
    /// 只读检查指定稳定Face及同源roots是否属于当前面上Line基础上下文。
    /// 复用源表预算、完整decode、原生Plane及全部散边端点/面域准入；不升级v1或申请ID。
    /// 不保证任意两点成功：点段、近端点、T/X/排列及实际新增预算仍由插入入口检查。
    /// 同源Plane组的源表/参与边/排列预算在安装时检查；不能每帧重复完整decode。
    pub fn check_planar_face_line_context(
        &self,
        face_id: &str,
        budget: Budget,
    ) -> Result<(), Error> {
        // 旧check_context是纯读资格，不批准插入预算；新Scope DTO仍审核其实际工作预算。
        let read_budget = Budget {
            max_source_elements: budget.max_source_elements,
            ..Default::default()
        };
        match self.planar_face_line_scope(face_id, read_budget) {
            Ok(_) => return Ok(()),
            Err(Error::UnsupportedSource) => {}
            Err(error) => return Err(error),
        }
        check_source_budget(self, budget)?;
        let context = Context::from_budget_checked_source(self, face_id)?;
        match context.loose_inputs(self.tolerance, |_| Ok(())) {
            Ok(_) => Ok(()),
            Err(Error::UnsupportedSource) => {
                super::patch::check_context(context, self.tolerance, budget)
            }
            Err(error) => Err(error),
        }
    }
}

/// 完整来源/段验证及精确重复NoOp之后，才为实际新增一笔收取建图预算。
pub(super) fn check_insertion_budget(old_edges: usize, budget: Budget) -> Result<(), Error> {
    check_plane_budget(old_edges.checked_add(1).ok_or(Error::Budget)?, budget)
}

/// 既有平面事实只收取当前规模；新增一笔的预算由上方唯一插入门收取。
pub(super) fn check_plane_budget(n: usize, budget: Budget) -> Result<(), Error> {
    if n > budget.max_plane_edges
        || n > 64
        || n.checked_mul(n)
            .and_then(|n| n.checked_mul(2))
            .ok_or(Error::Budget)?
            > budget.max_arrangement_half_edges
    {
        return Err(Error::Budget);
    }
    Ok(())
}

pub(super) fn line(id: usize, points: [[f32; 2]; 2]) -> PlanarCurveInput<usize, ParametricCurve> {
    PlanarCurveInput {
        source_id: id,
        curve: ParametricCurve::Line {
            start: XYZ::new(points[0][0], points[0][1], 0.0),
            end: XYZ::new(points[1][0], points[1][1], 0.0),
        },
    }
}

pub(super) fn certify_length(pair: [XYZ<f32>; 2], tolerance: f32) -> Result<(), Error> {
    LineLengthPolicy::SourceResolution.certify(pair, tolerance)
}

pub(super) fn certify_endpoint_separation(
    old: [XYZ<f32>; 2],
    new: [XYZ<f32>; 2],
    tolerance: f32,
) -> Result<(), Error> {
    for a in old {
        for b in new {
            if a != b
                && !matches!(
                    classify_point_distance_f32(a, b, tolerance),
                    Ok(PointDistanceRelation::Outside)
                )
            {
                // 吸附必须先给出真正同一源端点；排列的容差焊接不是稳定身份授权。
                return Err(Error::UncertifiedJunction);
            }
        }
    }
    Ok(())
}

/// 原完整边的精确重复资格；不查询排列、不焊近点，不申请持久身份。
pub(super) fn duplicate(
    decoded: &DecodedDirectBody,
    edges: &[EdgeId],
    points: [XYZ<f32>; 2],
) -> bool {
    edges.iter().any(|id| {
        let edge = &decoded.topology.edges[id.0];
        let a = decoded.topology.vertices[edge.start_vertex.0].point;
        let b = decoded.topology.vertices[edge.end_vertex.0].point;
        [a, b] == points || [b, a] == points
    })
}
