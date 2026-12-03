//! NURBS验证与解析微分适配，基函数/有理导数只消费原Owner。
use super::{IntersectionError as Error, Surface, numeric};
use crate::{
    NurbsSurface, NurbsSurfaceDifferentialError as NurbsError, evaluate_nurbs_surface_jet,
};
use rcmg_core::XYZ;

/// 经控制网、权重、节点布局和有限原生域检查的借用适配。
pub struct NurbsIntersectionSurface<'a> {
    surface: &'a NurbsSurface,
    domain: ((f32, f32), (f32, f32)),
}
impl<'a> NurbsIntersectionSurface<'a> {
    /// 不复制作者数据；解析微分仍由原NURBS Owner计算。
    pub fn new(surface: &'a NurbsSurface) -> Result<Self, Error> {
        let u = *surface
            .u_knots
            .get(surface.u_degree)
            .ok_or(Error::InvalidInput)?;
        let v = *surface
            .v_knots
            .get(surface.v_degree)
            .ok_or(Error::InvalidInput)?;
        let (nu, nv) = crate::nurbs_differential::validate(surface, u, v).map_err(map_error)?;
        let domain = ((u, surface.u_knots[nu]), (v, surface.v_knots[nv]));
        if !numeric::valid_range(domain.0) || !numeric::valid_range(domain.1) {
            return Err(Error::InvalidInput);
        }
        Ok(Self { surface, domain })
    }
}
impl Surface<f32> for NurbsIntersectionSurface<'_> {
    fn evaluate(&self, u: f32, v: f32) -> XYZ<f32> {
        self.surface.evaluate(u, v)
    }
    fn normal(&self, u: f32, v: f32) -> XYZ<f32> {
        evaluate_nurbs_surface_jet(self.surface, u, v)
            .map(|j| j.normal)
            .unwrap_or(XYZ::new(f32::NAN, f32::NAN, f32::NAN))
    }
    fn derivative_u(&self, u: f32, v: f32) -> XYZ<f32> {
        self.differential(u, v)
            .map(|j| j[1])
            .unwrap_or(XYZ::new(f32::NAN, f32::NAN, f32::NAN))
    }
    fn derivative_v(&self, u: f32, v: f32) -> XYZ<f32> {
        self.differential(u, v)
            .map(|j| j[2])
            .unwrap_or(XYZ::new(f32::NAN, f32::NAN, f32::NAN))
    }
    fn differential(&self, u: f32, v: f32) -> Result<[XYZ<f32>; 3], Error> {
        let jet = evaluate_nurbs_surface_jet(self.surface, u, v).map_err(map_error)?;
        Ok([jet.point, jet.derivative_u, jet.derivative_v])
    }
    fn parameter_range(&self) -> ((f32, f32), (f32, f32)) {
        self.domain
    }
}
fn map_error(error: NurbsError) -> Error {
    match error {
        NurbsError::InvalidLayout => Error::InvalidInput,
        NurbsError::ParameterOutOfDomain => Error::OutsideDomain,
        NurbsError::NonFiniteData => Error::NonFinite,
        NurbsError::DegenerateWeight | NurbsError::SingularFrame => Error::SingularJacobian,
    }
}
