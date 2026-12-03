//! RCMG 精确曲线和曲面的 IGES 几何实体写入。

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use rcmg_core::XYZ;
use rcmg_topo::{BRepEdge, CurveGeometry, SurfaceGeometry};

use super::IgesExportError;
use super::writer::{IgesWriter, boolean, integer, number};

pub(super) fn edge_curve(
    writer: &mut IgesWriter,
    edge: &BRepEdge,
    start: XYZ<f32>,
    end: XYZ<f32>,
) -> Result<i32, IgesExportError> {
    match &edge.curve {
        CurveGeometry::Line { .. } => {
            Ok(writer.add(110, 0, None, "LINE", coordinates(&[start, end])))
        }
        CurveGeometry::Arc { center, .. } => circular_arc(
            writer,
            *center,
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(1.0, 0.0, 0.0),
            start,
            end,
        ),
        CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction,
            ..
        } => circular_arc(writer, *center, *normal, *reference_direction, start, end),
        CurveGeometry::Nurbs(curve) => {
            let points = curve.control_points();
            let weights = curve.weights();
            if points.len() <= curve.degree() || weights.len() != points.len() {
                return Err(IgesExportError::InvalidInput("NURBS 曲线布局无效".into()));
            }
            let polynomial = weights.iter().all(|weight| (*weight - 1.0).abs() <= 1.0e-6);
            let mut values = vec![
                integer(points.len() - 1),
                integer(curve.degree()),
                "0".into(),
                "0".into(),
                boolean(polynomial),
                "0".into(),
            ];
            values.extend(curve.knots().iter().map(|value| number(*value)));
            values.extend(weights.iter().map(|value| number(*value)));
            values.extend(coordinates(points));
            let lower = edge.parameter_range.0.min(edge.parameter_range.1);
            let upper = edge.parameter_range.0.max(edge.parameter_range.1);
            values.extend([
                number(lower),
                number(upper),
                "0.0".into(),
                "0.0".into(),
                "1.0".into(),
            ]);
            Ok(writer.add(126, 0, None, "NURBCRV", values))
        }
        _ => Err(IgesExportError::UnsupportedGeometry(
            "程序化扫掠或放样边".into(),
        )),
    }
}

pub(super) fn surface(
    writer: &mut IgesWriter,
    value: &SurfaceGeometry,
) -> Result<i32, IgesExportError> {
    let canonical = crate::exact_exchange_surface::canonical_exchange_surface(value);
    let value = canonical.as_ref().unwrap_or(value);
    match value {
        SurfaceGeometry::Plane(surface) => {
            let normal = unit(surface.u_axis.cross(surface.v_axis), "平面法向")?;
            Ok(writer.add(
                108,
                0,
                None,
                "PLANE",
                vec![
                    number(normal.x),
                    number(normal.y),
                    number(normal.z),
                    number(normal.dot(surface.origin)),
                    "0".into(),
                ],
            ))
        }
        SurfaceGeometry::Cylinder(surface) => Ok(writer.add(
            192,
            0,
            None,
            "CYLINDER",
            axis_values(surface.origin, surface.axis, &[surface.radius]),
        )),
        SurfaceGeometry::Sphere(surface) => {
            let mut values = coordinates(&[surface.center]);
            values.push(number(surface.radius));
            Ok(writer.add(196, 0, None, "SPHERE", values))
        }
        SurfaceGeometry::Cone(surface) => Ok(writer.add(
            194,
            0,
            None,
            "CONE",
            axis_values(surface.apex, surface.axis, &[surface.half_angle]),
        )),
        SurfaceGeometry::Torus(surface) => Ok(writer.add(
            198,
            0,
            None,
            "TORUS",
            axis_values(
                surface.center,
                surface.axis,
                &[surface.major_radius, surface.minor_radius],
            ),
        )),
        SurfaceGeometry::Nurbs(surface) => {
            let rows = &surface.control_points;
            let u_count = rows.len();
            let v_count = rows.first().map(Vec::len).unwrap_or(0);
            if u_count == 0
                || v_count == 0
                || rows.iter().any(|row| row.len() != v_count)
                || surface.weights.len() != u_count
                || surface.weights.iter().any(|row| row.len() != v_count)
            {
                return Err(IgesExportError::InvalidInput("NURBS 曲面布局无效".into()));
            }
            let polynomial = surface
                .weights
                .iter()
                .flatten()
                .all(|weight| (*weight - 1.0).abs() <= 1.0e-6);
            let mut values = vec![
                integer(u_count - 1),
                integer(v_count - 1),
                integer(surface.u_degree),
                integer(surface.v_degree),
                "0".into(),
                "0".into(),
                boolean(polynomial),
                "0".into(),
                "0".into(),
            ];
            values.extend(surface.u_knots.iter().map(|value| number(*value)));
            values.extend(surface.v_knots.iter().map(|value| number(*value)));
            values.extend(surface.weights.iter().flatten().map(|value| number(*value)));
            values.extend(
                rows.iter()
                    .flatten()
                    .flat_map(|point| [number(point.x), number(point.y), number(point.z)]),
            );
            let u = knot_range(&surface.u_knots, surface.u_degree)?;
            let v = knot_range(&surface.v_knots, surface.v_degree)?;
            values.extend([number(u.0), number(u.1), number(v.0), number(v.1)]);
            Ok(writer.add(128, 0, None, "NURBSRF", values))
        }
        _ => Err(IgesExportError::UnsupportedGeometry(
            "程序化生成曲面".into(),
        )),
    }
}

fn circular_arc(
    writer: &mut IgesWriter,
    center: XYZ<f32>,
    normal: XYZ<f32>,
    reference: XYZ<f32>,
    start: XYZ<f32>,
    end: XYZ<f32>,
) -> Result<i32, IgesExportError> {
    let z = unit(normal, "圆弧法向")?;
    let x_candidate = reference - z * reference.dot(z);
    let x = unit(x_candidate, "圆弧参考方向")?;
    let y = z.cross(x);
    let transform = writer.add(
        124,
        0,
        None,
        "XFORM",
        vec![
            number(x.x),
            number(y.x),
            number(z.x),
            number(center.x),
            number(x.y),
            number(y.y),
            number(z.y),
            number(center.y),
            number(x.z),
            number(y.z),
            number(z.z),
            number(center.z),
        ],
    );
    let first = start - center;
    let last = end - center;
    let values = vec![
        "0.0".into(),
        "0.0".into(),
        "0.0".into(),
        number(first.dot(x)),
        number(first.dot(y)),
        number(last.dot(x)),
        number(last.dot(y)),
    ];
    Ok(writer.add(100, 0, Some(transform), "ARC", values))
}

fn axis_values(origin: XYZ<f32>, axis: XYZ<f32>, trailing: &[f32]) -> Vec<String> {
    let mut values = coordinates(&[origin, axis]);
    values.extend(trailing.iter().map(|value| number(*value)));
    values
}

fn coordinates(points: &[XYZ<f32>]) -> Vec<String> {
    points
        .iter()
        .flat_map(|point| [number(point.x), number(point.y), number(point.z)])
        .collect()
}

fn unit(value: XYZ<f32>, label: &str) -> Result<XYZ<f32>, IgesExportError> {
    let length = value.length();
    if !length.is_finite() || length <= 1.0e-12 {
        return Err(IgesExportError::InvalidInput(format!("{label}退化")));
    }
    Ok(value / length)
}

fn knot_range(values: &[f32], degree: usize) -> Result<(f32, f32), IgesExportError> {
    let lower = values.get(degree).copied();
    let upper = values.get(values.len().saturating_sub(degree + 1)).copied();
    match (lower, upper) {
        (Some(lower), Some(upper)) if lower <= upper => Ok((lower, upper)),
        _ => Err(IgesExportError::InvalidInput("NURBS 节点范围无效".into())),
    }
}
