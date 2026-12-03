//! 平面分割的面积守恒准入；面积/参数域计算只调用原公共实现。
use super::super::DirectBodySourceError as Error;
use crate::exact_face_area::{ExactFaceAreaOptions, measure_face_area_with_boundary};
use core::marker::PhantomData;
use rcmg_mesh::{CertifiedF32Boundary, MetricBoundary, PolygonBoundaryPolicy};
use rcmg_topo::{
    BRepTopology, ExactParameterFaceDomain, FaceId, PCurveDomainOptions, SurfaceGeometry,
};

pub(in crate::direct_body_source) struct PartitionAudit<P = MetricBoundary> {
    before: f64,
    options: ExactFaceAreaOptions,
    boundary: PhantomData<P>,
}

impl PartitionAudit {
    pub(in crate::direct_body_source) fn new(
        topology: &BRepTopology,
        face: FaceId,
        tolerance: f32,
    ) -> Result<Self, Error> {
        Self::build(topology, face, tolerance)
    }

    /// 仅由完整Source/同Plane全Line/native准入后的Region调用，不授予任意曲线资格。
    pub(in crate::direct_body_source) fn new_line_network(
        topology: &BRepTopology,
        face: FaceId,
        tolerance: f32,
    ) -> Result<PartitionAudit<CertifiedF32Boundary>, Error> {
        PartitionAudit::<CertifiedF32Boundary>::build(topology, face, tolerance)
    }
}

impl<P: PolygonBoundaryPolicy> PartitionAudit<P> {
    fn build(topology: &BRepTopology, face: FaceId, tolerance: f32) -> Result<Self, Error> {
        let SurfaceGeometry::Plane(plane) = &topology.faces[face.0].surface else {
            return Err(Error::UnsupportedGeometry("印刻面不是Plane"));
        };
        let parameter_tolerance =
            crate::exact_planar_pcurve::PlanarCoordinates::try_new(*plane, tolerance)
                .map_err(Error::PlanarCoordinates)?
                .parameter_tolerance()
                .map_err(Error::PlanarCoordinates)?;
        let domain = ExactParameterFaceDomain::from_topology(topology, face)
            .map_err(|_| Error::InvalidTopology("平面印刻面积参数域无效"))?;
        let outer = domain
            .outer
            .signed_area(PCurveDomainOptions {
                tolerance: parameter_tolerance,
                max_depth: 12,
            })
            .map_err(|_| Error::InvalidTopology("平面印刻面积预算无法建立"))?;
        // Line/Plane积分仅有f32源数据舍入；用原外环面积及原Jacobian给面积量纲预算。
        // 不能拿长度容差直接比较面积，也不通过盲目增加递归掩盖不可表示的输入。
        let scale = f64::from(outer.abs()) * f64::from(plane.u_axis.cross(plane.v_axis).length());
        let linear_tolerance = f64::from(tolerance);
        let budget = scale * f64::from(f32::EPSILON) * 32.0 + linear_tolerance * linear_tolerance;
        if !budget.is_finite() || budget <= 0.0 {
            return Err(Error::InvalidTopology("平面印刻面积预算非有限"));
        }
        let options = ExactFaceAreaOptions {
            boundary_tolerance: parameter_tolerance,
            integration_tolerance: budget,
            maximum_depth: 12,
        };
        let before =
            measure_face_area_with_boundary::<P>(topology, face, options).map_err(Error::Area)?;
        Ok(Self {
            before,
            options,
            boundary: PhantomData,
        })
    }

    pub(in crate::direct_body_source) fn validate(
        &self,
        topology: &BRepTopology,
        faces: impl IntoIterator<Item = FaceId>,
    ) -> Result<(), Error> {
        let mut after = 0.0;
        let mut count = 1;
        for face in faces {
            after += measure_face_area_with_boundary::<P>(topology, face, self.options)
                .map_err(Error::Area)?;
            count += 1;
        }
        let budget = self.options.integration_tolerance * f64::from(count);
        if !after.is_finite() || (after - self.before).abs() > budget {
            return Err(Error::InvalidTopology("平面印刻分区面积不守恒"));
        }
        Ok(())
    }
}
