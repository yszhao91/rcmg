//! 同一CPU Owner的只读面/根上下文；不是试画、作者或持久缓存。
use super::super::{
    DecodedDirectBody, DirectBodySource, DirectBodySourceError as SourceError, index,
};
use super::{DirectBodyLineError as Error, input};
use crate::{constraints::ParametricCurve, exact_planar_pcurve::PlanarCoordinates};
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    EdgeId, ExactParameterFaceDomain, ExactTopologyEntity, FaceId, PCurveDomainOptions,
    ParameterFaceLocation, SurfaceGeometry, TessellatedParameterFace,
    planar_arrangement::PlanarCurveInput,
};

pub(super) struct Context {
    pub decoded: DecodedDirectBody,
    pub face: FaceId,
    pub plane: PlaneSurface<f32>,
    pub domain: ExactParameterFaceDomain,
    pub domain_options: PCurveDomainOptions,
    pub loose: Vec<EdgeId>,
    pub parameter_tolerance: f32,
    coordinates: PlanarCoordinates,
    classifier: TessellatedParameterFace,
    input_capacity: usize,
}

impl Context {
    /// 两个唯一调用方先检查同一source预算；执行方仍保UV有限值在decode之前。
    pub(super) fn from_budget_checked_source(
        source: &DirectBodySource,
        face_id: &str,
    ) -> Result<Self, Error> {
        let decoded = source.to_brep()?;
        let at = index::locate(
            &decoded.index,
            face_id,
            super::super::DirectBodyElementKind::Face,
        )?;
        let face = FaceId(at);
        let SurfaceGeometry::Plane(plane) = decoded.topology.faces[at].surface else {
            return Err(Error::UnsupportedSource);
        };
        let loose = roots(&decoded)?;
        let n = loose.len().checked_add(1).ok_or(Error::Budget)?;
        let coordinates = PlanarCoordinates::try_new(plane, source.tolerance)
            .map_err(SourceError::PlanarCoordinates)?;
        let parameter_tolerance = coordinates
            .parameter_tolerance()
            .map_err(SourceError::PlanarCoordinates)?;
        let domain_options = PCurveDomainOptions {
            tolerance: parameter_tolerance,
            max_depth: 12,
        };
        let domain = ExactParameterFaceDomain::from_topology(&decoded.topology, face)
            .map_err(|_| SourceError::InvalidTopology("Line目标原面参数域无效"))?;
        let classifier = domain
            .tessellate(domain_options)
            .map_err(|_| SourceError::InvalidTopology("Line目标原面无法分类"))?;
        Ok(Self {
            decoded,
            face,
            plane,
            domain,
            domain_options,
            loose,
            parameter_tolerance,
            coordinates,
            classifier,
            input_capacity: n,
        })
    }

    pub(super) fn project(&self, point: XYZ<f32>) -> Result<[f32; 2], Error> {
        self.coordinates
            .project_point(point)
            .map_err(|e| SourceError::PlanarCoordinates(e).into())
    }

    pub(super) fn contains(&self, pair: [[f32; 2]; 2]) -> bool {
        pair.iter()
            .all(|&p| self.classifier.classify(p) == ParameterFaceLocation::Inside)
            && self
                .classifier
                .segment_crossings(pair[0], pair[1], 0.0)
                .is_empty()
    }

    /// 完整原散边校验正文只此一份；执行方在原位置补新点段的端点分离规则。
    pub(super) fn loose_inputs(
        &self,
        tolerance: f32,
        mut check_junction: impl FnMut([XYZ<f32>; 2]) -> Result<(), Error>,
    ) -> Result<Vec<PlanarCurveInput<usize, ParametricCurve>>, Error> {
        let mut inputs = Vec::with_capacity(self.input_capacity);
        for id in &self.loose {
            let curve = self.edge_input(*id, tolerance, &mut check_junction)?;
            let crate::constraints::ParametricCurve::Line { start, end } = &curve.curve else {
                return Err(Error::UnsupportedSource);
            };
            let pair = [[start.x, start.y], [end.x, end.y]];
            if !self.contains(pair) {
                return Err(Error::UnsupportedSource);
            }
            inputs.push(curve);
        }
        Ok(inputs)
    }

    /// 同一原支撑/端点/Plane投影正文供Face与Root共用。
    pub(super) fn edge_input(
        &self,
        id: EdgeId,
        tolerance: f32,
        check_junction: impl FnMut([XYZ<f32>; 2]) -> Result<(), Error>,
    ) -> Result<PlanarCurveInput<usize, ParametricCurve>, Error> {
        input::edge_input(
            &self.decoded,
            &self.coordinates,
            id,
            tolerance,
            check_junction,
        )
    }
}

impl DecodedDirectBody {
    /// 只读检查Line表示允许的根家族；借同次解码，无分配、不重复decode。
    /// 这不证明Face归属、散边共面/内部、具体点段或插入预算，执行仍走完整Context。
    pub fn check_planar_face_line_root_scope(&self) -> Result<(), Error> {
        check_roots(self, |_| {})
    }
}

fn roots(decoded: &DecodedDirectBody) -> Result<Vec<EdgeId>, Error> {
    let mut edges = Vec::new();
    check_roots(decoded, |id| edges.push(id))?;
    Ok(edges)
}

fn check_roots(decoded: &DecodedDirectBody, mut edge: impl FnMut(EdgeId)) -> Result<(), Error> {
    let mut surface = 0;
    for root in &decoded.roots {
        match root {
            ExactTopologyEntity::Solid(0) if decoded.topology.solids.len() == 1 => surface += 1,
            ExactTopologyEntity::Shell(id)
                if id.0 == 0
                    && decoded.topology.solids.is_empty()
                    && decoded.topology.shells.len() == 1
                    && !decoded.topology.shells[0].closed =>
            {
                surface += 1
            }
            ExactTopologyEntity::Edge(id)
                if matches!(
                    decoded.topology.edges[id.0].curve,
                    rcmg_topo::CurveGeometry::Line { .. }
                ) =>
            {
                edge(*id)
            }
            _ => return Err(Error::UnsupportedSource),
        }
    }
    if surface != 1 {
        return Err(Error::UnsupportedSource);
    }
    Ok(())
}
