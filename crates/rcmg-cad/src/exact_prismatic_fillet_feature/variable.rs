//! 直棱柱变半径圆角的截面几何。

use rcmg_core::XYZ;
use rcmg_surface::CylindricalSurface;
use rcmg_topo::CurveGeometry;

use crate::{
    ExactFeatureError, ExactIntersectionCurve3, ExactPlane, PlaneCylinderIntersection,
    exact_intersection_curve_brep::brep_curve, intersect_plane_cylinder,
};

use super::{FilletGeometry, conic_range, kernel, kernel_display};

/// 构造一个内部半径站点的圆弧截面。
pub(super) fn intermediate_section(
    geometry: &FilletGeometry,
    source: XYZ<f32>,
    radius: f32,
    start: XYZ<f32>,
    end: XYZ<f32>,
    tolerance: f32,
) -> Result<(CurveGeometry, (f32, f32)), ExactFeatureError> {
    let center = super::geometry::center_for_radius(
        source,
        geometry.bisector,
        geometry.interior_angle,
        radius,
    );
    let plane_v = geometry.axis.cross(geometry.first_inward).normalize();
    let plane = ExactPlane::from_frame(source, geometry.first_inward, plane_v, tolerance)
        .map_err(|error| kernel_display("FILLET_VARIABLE_STATION_PLANE", error))?;
    let cylinder = CylindricalSurface::new(center, geometry.axis, radius);
    let curve = match intersect_plane_cylinder(plane, cylinder, tolerance)
        .map_err(|error| kernel_display("FILLET_VARIABLE_STATION_CONIC", error))?
    {
        PlaneCylinderIntersection::Circle(value) => ExactIntersectionCurve3::Circle(value),
        _ => {
            return Err(kernel(
                "FILLET_VARIABLE_STATION_CONIC",
                "内部半径站点没有产生圆截线",
            ));
        }
    };
    let range = conic_range(&curve, start, end)?;
    brep_curve(&curve, range)
        .map_err(|error| kernel_display("FILLET_VARIABLE_STATION_CURVE", error))
}
