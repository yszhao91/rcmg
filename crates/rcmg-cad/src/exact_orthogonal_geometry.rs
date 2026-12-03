//! 正交与相似变换共享的精确曲线、曲面参数映射。

use crate::{ExactOrthogonalTransform, ExactOrthogonalTransformError};
use alloc::boxed::Box;
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, SurfaceGeometry, SweepLaw};

/// 几何内核使用的统一“正交部分 + 正长度比例”表示。
#[derive(Debug, Clone, Copy)]
pub(crate) struct ExactGeometryTransform {
    orthogonal: ExactOrthogonalTransform,
    pub(crate) scale: f32,
}
impl ExactGeometryTransform {
    pub(crate) const fn new(orthogonal: ExactOrthogonalTransform, scale: f32) -> Self {
        Self { orthogonal, scale }
    }
    pub(crate) fn point(self, v: XYZ<f32>) -> XYZ<f32> {
        self.orthogonal.vector(v) * self.scale + self.orthogonal.translation()
    }
    fn vector(self, v: XYZ<f32>) -> XYZ<f32> {
        self.orthogonal.vector(v) * self.scale
    }
    fn direction(self, v: XYZ<f32>) -> XYZ<f32> {
        self.orthogonal.vector(v)
    }
    fn axial_direction(self, v: XYZ<f32>) -> XYZ<f32> {
        self.orthogonal.axial_vector(v)
    }
    fn length(self, v: f32) -> f32 {
        v * self.scale
    }
    fn normal_distance(self, v: f32) -> f32 {
        v * self.scale * self.orthogonal.determinant()
    }
    pub(crate) const fn handedness(self) -> f32 {
        self.orthogonal.determinant()
    }
    fn changes_length(self) -> bool {
        (self.scale - 1.0).abs() > 1.0e-6
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ParameterPolicy {
    Preserve,
    Rebuild,
}

pub(crate) fn transform_curve(
    value: &CurveGeometry,
    t: ExactGeometryTransform,
) -> Result<CurveGeometry, ExactOrthogonalTransformError> {
    Ok(match value {
        CurveGeometry::Nurbs(v) => CurveGeometry::Nurbs(v.transformed(|point| t.point(point))),
        CurveGeometry::Line { start, end } => CurveGeometry::Line {
            start: t.point(*start),
            end: t.point(*end),
        },
        CurveGeometry::Arc {
            center,
            radius,
            start_angle,
            end_angle,
        } => CurveGeometry::CircularArc {
            center: t.point(*center),
            normal: t.axial_direction(XYZ::new(0.0, 0.0, 1.0)),
            reference_direction: t.direction(XYZ::new(1.0, 0.0, 0.0)),
            radius: t.length(*radius),
            start_angle: *start_angle,
            end_angle: *end_angle,
        },
        CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction,
            radius,
            start_angle,
            end_angle,
        } => CurveGeometry::CircularArc {
            center: t.point(*center),
            normal: t.axial_direction(*normal),
            reference_direction: t.direction(*reference_direction),
            radius: t.length(*radius),
            start_angle: *start_angle,
            end_angle: *end_angle,
        },
        CurveGeometry::SweepRail {
            law,
            profile_offset,
        } => CurveGeometry::SweepRail {
            law: Box::new(transform_sweep_law(law, t)?),
            profile_offset: sweep_point(*profile_offset, t),
        },
        CurveGeometry::LoftRail {
            section_points,
            closed,
            smooth,
        } => CurveGeometry::LoftRail {
            section_points: section_points.iter().map(|p| t.point(*p)).collect(),
            closed: *closed,
            smooth: *smooth,
        },
    })
}
pub(crate) fn transform_surface(
    value: &SurfaceGeometry,
    t: ExactGeometryTransform,
) -> Result<(SurfaceGeometry, ParameterPolicy), ExactOrthogonalTransformError> {
    let p = ParameterPolicy::Preserve;
    let r = ParameterPolicy::Rebuild;
    Ok(match value {
        SurfaceGeometry::Offset { base, distance } => {
            let (base, policy) = transform_surface(base, t)?;
            (
                SurfaceGeometry::Offset {
                    base: Box::new(base),
                    distance: t.normal_distance(*distance),
                },
                policy,
            )
        }
        SurfaceGeometry::Nurbs(v) => {
            let mut q = v.clone();
            for row in &mut q.control_points {
                row.iter_mut().for_each(|x| *x = t.point(*x));
            }
            (SurfaceGeometry::Nurbs(q), p)
        }
        SurfaceGeometry::RationalTriangularBezier(v) => {
            let q = rcmg_surface::RationalTriangularBezierSurface::new(
                v.degree(),
                v.control_points()
                    .iter()
                    .copied()
                    .map(|point| t.point(point))
                    .collect(),
                v.weights().to_vec(),
            )
            .map_err(|_| {
                ExactOrthogonalTransformError::UnsupportedSurface("有理三角 Bé塞尔控制网变换失败")
            })?;
            (SurfaceGeometry::RationalTriangularBezier(q), p)
        }
        SurfaceGeometry::Plane(v) => {
            let mut q = *v;
            q.origin = t.point(q.origin);
            q.u_axis = t.direction(q.u_axis);
            q.v_axis = t.direction(q.v_axis);
            (
                SurfaceGeometry::Plane(q),
                if t.changes_length() { r } else { p },
            )
        }
        SurfaceGeometry::Cylinder(v) => {
            let mut q = *v;
            q.origin = t.point(q.origin);
            q.axis = t.direction(q.axis);
            q.radius = t.length(q.radius);
            (SurfaceGeometry::Cylinder(q), r)
        }
        SurfaceGeometry::Sphere(v) => {
            let mut q = *v;
            q.center = t.point(q.center);
            q.radius = t.length(q.radius);
            (SurfaceGeometry::Sphere(q), r)
        }
        SurfaceGeometry::Cone(v) => {
            let mut q = *v;
            q.apex = t.point(q.apex);
            q.axis = t.direction(q.axis);
            (SurfaceGeometry::Cone(q), r)
        }
        SurfaceGeometry::Torus(v) => {
            let mut q = *v;
            q.center = t.point(q.center);
            q.axis = t.direction(q.axis);
            q.major_radius = t.length(q.major_radius);
            q.minor_radius = t.length(q.minor_radius);
            (SurfaceGeometry::Torus(q), r)
        }
        SurfaceGeometry::Revolution(v) => {
            let mut q = v.clone();
            q.origin = t.point(q.origin);
            q.axis = t.axial_direction(q.axis);
            q.profile_points.iter_mut().for_each(|x| *x = t.point(*x));
            (SurfaceGeometry::Revolution(q), p)
        }
        SurfaceGeometry::Loft(v) => {
            let mut q = v.clone();
            for s in &mut q.sections {
                s.iter_mut().for_each(|x| *x = t.point(*x));
            }
            (SurfaceGeometry::Loft(q), p)
        }
        SurfaceGeometry::Extrusion(v) => {
            let mut q = v.clone();
            q.profile_points.iter_mut().for_each(|x| *x = t.point(*x));
            q.direction = t.vector(q.direction);
            (SurfaceGeometry::Extrusion(q), p)
        }
        SurfaceGeometry::Ruled(v) => {
            let mut q = v.clone();
            q.curve1_points.iter_mut().for_each(|x| *x = t.point(*x));
            q.curve2_points.iter_mut().for_each(|x| *x = t.point(*x));
            (SurfaceGeometry::Ruled(q), p)
        }
        SurfaceGeometry::CurveExtrusion { profile, direction } => (
            SurfaceGeometry::CurveExtrusion {
                profile: transform_curve(profile, t)?,
                direction: t.vector(*direction),
            },
            p,
        ),
        SurfaceGeometry::CurveRevolution {
            profile,
            profile_parameter_range,
            axis_origin,
            axis_direction,
            start_angle,
            end_angle,
        } => (
            SurfaceGeometry::CurveRevolution {
                profile: transform_curve(profile, t)?,
                profile_parameter_range: *profile_parameter_range,
                axis_origin: t.point(*axis_origin),
                axis_direction: t.axial_direction(*axis_direction),
                start_angle: *start_angle,
                end_angle: *end_angle,
            },
            p,
        ),
        SurfaceGeometry::CurveSweep {
            profile,
            profile_parameter_range,
            law,
        } => (
            SurfaceGeometry::CurveSweep {
                profile: transform_sweep_profile(profile, t)?,
                profile_parameter_range: *profile_parameter_range,
                law: transform_sweep_law(law, t)?,
            },
            p,
        ),
        SurfaceGeometry::CurveLoft {
            sections,
            section_parameter_ranges,
            section_parameters,
            closed,
            ruled,
            start_condition,
            end_condition,
        } => {
            let mut start = *start_condition;
            start.direction = t.vector(start.direction);
            let mut end = *end_condition;
            end.direction = t.vector(end.direction);
            (
                SurfaceGeometry::CurveLoft {
                    sections: sections
                        .iter()
                        .map(|c| transform_curve(c, t))
                        .collect::<Result<_, _>>()?,
                    section_parameter_ranges: section_parameter_ranges.clone(),
                    section_parameters: section_parameters.clone(),
                    closed: *closed,
                    ruled: *ruled,
                    start_condition: start,
                    end_condition: end,
                },
                p,
            )
        }
    })
}
fn transform_sweep_law(
    law: &SweepLaw,
    t: ExactGeometryTransform,
) -> Result<SweepLaw, ExactOrthogonalTransformError> {
    Ok(SweepLaw {
        path: Box::new(transform_curve(law.path.as_ref(), t)?),
        path_parameter_range: law.path_parameter_range,
        initial_x_axis: t.direction(law.initial_x_axis),
        twist_radians: law.twist_radians * t.handedness(),
        start_scale: law.start_scale,
        end_scale: law.end_scale,
    })
}
fn transform_sweep_profile(
    value: &CurveGeometry,
    t: ExactGeometryTransform,
) -> Result<CurveGeometry, ExactOrthogonalTransformError> {
    let local = ExactOrthogonalTransform::new(
        [[1.0, 0.0, 0.0], [0.0, t.handedness(), 0.0], [0.0, 0.0, 1.0]],
        XYZ::new(0.0, 0.0, 0.0),
    )?;
    transform_curve(value, ExactGeometryTransform::new(local, t.scale))
}
fn sweep_point(v: XYZ<f32>, t: ExactGeometryTransform) -> XYZ<f32> {
    XYZ::new(v.x * t.scale, v.y * t.scale * t.handedness(), v.z * t.scale)
}
