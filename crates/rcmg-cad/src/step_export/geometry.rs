//! RCMG 精确曲线和曲面的 STEP 几何实体写入。

use alloc::format;
use alloc::vec::Vec;

use rcmg_core::XYZ;
use rcmg_topo::{BRepEdge, CurveGeometry, SurfaceGeometry};

use super::StepExportError;
use super::writer::{StepWriter, integers, numbers, refs, step_number};

pub(super) fn point(writer: &mut StepWriter, value: XYZ<f32>) -> i32 {
    writer.add(format!("CARTESIAN_POINT('',{})", numbers(&[value.x, value.y, value.z])))
}

fn direction(writer: &mut StepWriter, value: XYZ<f32>) -> Result<i32, StepExportError> {
    let length = value.length();
    if !length.is_finite() || length <= 1.0e-12 {
        return Err(StepExportError::InvalidInput("STEP 方向向量退化".into()));
    }
    let value = value / length;
    Ok(writer.add(format!("DIRECTION('',{})", numbers(&[value.x, value.y, value.z]))))
}

fn placement(
    writer: &mut StepWriter,
    origin: XYZ<f32>,
    axis: XYZ<f32>,
    reference: XYZ<f32>,
) -> Result<i32, StepExportError> {
    let location = point(writer, origin);
    let axis = direction(writer, axis)?;
    let reference = direction(writer, reference)?;
    Ok(writer.add(format!("AXIS2_PLACEMENT_3D('',#{location},#{axis},#{reference})")))
}

pub(super) fn edge_curve(
    writer: &mut StepWriter,
    edge: &BRepEdge,
) -> Result<(i32, bool), StepExportError> {
    match &edge.curve {
        CurveGeometry::Line { start, end } => {
            let origin = point(writer, *start);
            let delta = *end - *start;
            let axis = direction(writer, delta)?;
            let vector = writer.add(format!("VECTOR('',#{axis},{})", step_number(delta.length())));
            Ok((writer.add(format!("LINE('',#{origin},#{vector})")), true))
        }
        CurveGeometry::Arc { center, radius, .. } => {
            let placement = placement(
                writer, *center, XYZ::new(0.0, 0.0, 1.0), XYZ::new(1.0, 0.0, 0.0),
            )?;
            Ok((writer.add(format!("CIRCLE('',#{placement},{})", step_number(*radius))),
                edge.parameter_range.1 >= edge.parameter_range.0))
        }
        CurveGeometry::CircularArc { center, normal, reference_direction, radius, .. } => {
            let placement = placement(writer, *center, *normal, *reference_direction)?;
            Ok((writer.add(format!("CIRCLE('',#{placement},{})", step_number(*radius))),
                edge.parameter_range.1 >= edge.parameter_range.0))
        }
        CurveGeometry::Nurbs(curve) => {
            if curve.weights().iter().any(|weight| (*weight - 1.0).abs() > 1.0e-6) {
                return Err(StepExportError::UnsupportedGeometry("有理 NURBS 曲线".into()));
            }
            let controls = curve.control_points().iter().map(|value| point(writer, *value)).collect::<Vec<_>>();
            let (knots, multiplicities) = compress_knots(curve.knots());
            let entity = writer.add(format!(
                "B_SPLINE_CURVE_WITH_KNOTS('',{}, {},.UNSPECIFIED.,.F.,.F.,{},{},.UNSPECIFIED.)",
                curve.degree(), refs(&controls), integers(&multiplicities), numbers(&knots),
            ));
            Ok((entity, edge.parameter_range.1 >= edge.parameter_range.0))
        }
        _ => Err(StepExportError::UnsupportedGeometry("程序化扫掠或放样边".into())),
    }
}

pub(super) fn surface(
    writer: &mut StepWriter,
    value: &SurfaceGeometry,
) -> Result<i32, StepExportError> {
    let canonical = crate::exact_exchange_surface::canonical_exchange_surface(value);
    let value = canonical.as_ref().unwrap_or(value);
    match value {
        SurfaceGeometry::Plane(surface) => {
            let placement = placement(
                writer, surface.origin, surface.u_axis.cross(surface.v_axis), surface.u_axis,
            )?;
            Ok(writer.add(format!("PLANE('',#{placement})")))
        }
        SurfaceGeometry::Cylinder(surface) => {
            let placement = placement(writer, surface.origin, surface.axis, local_x(surface.axis))?;
            Ok(writer.add(format!("CYLINDRICAL_SURFACE('',#{placement},{})", step_number(surface.radius))))
        }
        SurfaceGeometry::Sphere(surface) => {
            let placement = placement(
                writer, surface.center, XYZ::new(0.0, 0.0, 1.0), XYZ::new(1.0, 0.0, 0.0),
            )?;
            Ok(writer.add(format!("SPHERICAL_SURFACE('',#{placement},{})", step_number(surface.radius))))
        }
        SurfaceGeometry::Cone(surface) => {
            let offset = 1.0_f32.max(surface.half_angle.tan().abs());
            let location = surface.apex + surface.axis * offset;
            let radius = offset * surface.half_angle.tan().abs();
            let placement = placement(writer, location, surface.axis, local_x(surface.axis))?;
            Ok(writer.add(format!("CONICAL_SURFACE('',#{placement},{},{})",
                step_number(radius), step_number(surface.half_angle))))
        }
        SurfaceGeometry::Torus(surface) => {
            let placement = placement(writer, surface.center, surface.axis, local_x(surface.axis))?;
            Ok(writer.add(format!("TOROIDAL_SURFACE('',#{placement},{},{})",
                step_number(surface.major_radius), step_number(surface.minor_radius))))
        }
        SurfaceGeometry::Nurbs(surface) => nurbs_surface(writer, surface),
        _ => Err(StepExportError::UnsupportedGeometry("程序化生成曲面".into())),
    }
}

fn nurbs_surface(
    writer: &mut StepWriter,
    surface: &rcmg_surface::NurbsSurface,
) -> Result<i32, StepExportError> {
    if surface.weights.iter().flatten().any(|weight| (*weight - 1.0).abs() > 1.0e-6) {
        return Err(StepExportError::UnsupportedGeometry("有理 NURBS 曲面".into()));
    }
    let rows = surface.control_points.iter().map(|row| {
        refs(&row.iter().map(|value| point(writer, *value)).collect::<Vec<_>>())
    }).collect::<Vec<_>>().join(",");
    let (u_knots, u_multiplicities) = compress_knots(&surface.u_knots);
    let (v_knots, v_multiplicities) = compress_knots(&surface.v_knots);
    Ok(writer.add(format!(
        "B_SPLINE_SURFACE_WITH_KNOTS('',{},{},({rows}),.UNSPECIFIED.,.F.,.F.,.F.,{},{},{},{},.UNSPECIFIED.)",
        surface.u_degree, surface.v_degree, integers(&u_multiplicities),
        integers(&v_multiplicities), numbers(&u_knots), numbers(&v_knots),
    )))
}

fn compress_knots(values: &[f32]) -> (Vec<f32>, Vec<usize>) {
    let mut knots = Vec::new();
    let mut multiplicities = Vec::new();
    for value in values {
        if knots.last().is_some_and(|last: &f32| (*last - *value).abs() <= f32::EPSILON) {
            if let Some(count) = multiplicities.last_mut() { *count += 1; }
        } else {
            knots.push(*value); multiplicities.push(1);
        }
    }
    (knots, multiplicities)
}

fn local_x(axis: XYZ<f32>) -> XYZ<f32> {
    let seed = if axis.x.abs() > 0.9 { XYZ::new(0.0, 1.0, 0.0) }
        else { XYZ::new(1.0, 0.0, 0.0) };
    (seed - axis * seed.dot(axis)).normalize()
}
