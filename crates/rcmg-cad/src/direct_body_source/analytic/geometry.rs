//! v3受限解析家族的系数关系验证；不把采样相似当作整条曲线一致。
use super::super::{DirectBodySourceError as Error, validate};
use crate::exact_planar_pcurve::PlanarCoordinates;
use rcmg_topo::{BRepTopology, CurveGeometry, ParametricCurve2D, SurfaceGeometry, evaluate_curve};

pub(in crate::direct_body_source) fn validate_geometry(
    t: &BRepTopology,
    tolerance: f32,
) -> Result<(), Error> {
    for (at, e) in t.edges.iter().enumerate() {
        if e.id.0 != at
            || e.degenerate
            || !e.parameter_range.0.is_finite()
            || !e.parameter_range.1.is_finite()
            || e.parameter_range.0 >= e.parameter_range.1
        {
            return Err(Error::InvalidTopology("解析边索引、退化或参数域无效"));
        }
        if rcmg_topo::analytic_curve_bounds(&e.curve, e.parameter_range).is_none() {
            return Err(Error::UnsupportedGeometry(
                "解析边未通过有限Line/CircularArc范围准入",
            ));
        }
        if let CurveGeometry::Line { start, end } = e.curve
            && (start == end
                || evaluate_curve(&e.curve, e.parameter_range.0)
                    == evaluate_curve(&e.curve, e.parameter_range.1))
        {
            return Err(Error::InvalidTopology("Line不能具有零支撑/零轨迹"));
        }
        let first = t.vertices[e.start_vertex.0].point;
        let last = t.vertices[e.end_vertex.0].point;
        if first == last {
            return Err(Error::InvalidTopology("本版解析边不接受闭合单边或零轨迹"));
        }
        close(
            first,
            evaluate_curve(&e.curve, e.parameter_range.0),
            tolerance,
        )?;
        close(
            last,
            evaluate_curve(&e.curve, e.parameter_range.1),
            tolerance,
        )?;
    }
    for (at, face) in t.faces.iter().enumerate() {
        if face.id.0 != at {
            return Err(Error::InvalidTopology("解析面稠密索引无效"));
        }
        match &face.surface {
            SurfaceGeometry::Plane(p) => validate::plane(super::super::DirectBodyPlane {
                origin: validate::point(p.origin),
                u_axis: validate::point(p.u_axis),
                v_axis: validate::point(p.v_axis),
            })?,
            SurfaceGeometry::CurveExtrusion {
                profile:
                    CurveGeometry::CircularArc {
                        normal,
                        reference_direction,
                        ..
                    },
                direction,
            } if finite(*direction) => {
                // 原认证方向谓词确证三个系数向量线性无关：任意角度切线与d均不平行。
                let (x, y) =
                    rcmg_topo::tessellation::circular_arc_axes(*normal, *reference_direction);
                let p = |v: rcmg_core::XYZ<f32>| [f64::from(v.x), f64::from(v.y), f64::from(v.z)];
                let sign = rcmg_geometry::orient3d_sign(p(x), p(y), p(*direction), [0.; 3])
                    .map_err(|_| Error::UnsupportedGeometry("侧壁坐标架超出认证谓词域"))?
                    .sign;
                if sign == rcmg_geometry::PredicateSign::Zero {
                    return Err(Error::InvalidTopology(
                        "圆弧拉伸方向与圆平面共面，曲面折叠/退化",
                    ));
                }
            }
            _ => {
                return Err(Error::UnsupportedGeometry(
                    "v3只接受Plane或CircularArc的CurveExtrusion",
                ));
            }
        }
    }
    for p in &t.pcurves {
        let edge = &t.edges[p.edge_id.0];
        let face = &t.faces[p.face_id.0];
        if p.parameter_range != edge.parameter_range {
            return Err(Error::InvalidTopology(
                "解析pcurve必须保持同一边完整原生参数域",
            ));
        }
        match &face.surface {
            SurfaceGeometry::Plane(plane) => {
                let expected = crate::exact_planar_pcurve::project_planar_curve(
                    &edge.curve,
                    edge.parameter_range,
                    *plane,
                    tolerance,
                )
                .map_err(Error::PlanarCoordinates)?;
                if matches!(edge.curve, CurveGeometry::CircularArc { .. }) {
                    if p.curve != expected {
                        return Err(Error::UnsupportedGeometry("圆弧pcurve必须是原精确平面投影"));
                    }
                    super::planar_relation::certify(&edge.curve, *plane, &p.curve, tolerance)?;
                } else if !matches!(p.curve, ParametricCurve2D::Line { .. }) {
                    return Err(Error::UnsupportedGeometry(
                        "Line边的Plane参数曲线必须是Line",
                    ));
                }
                for a in [p.parameter_range.0, p.parameter_range.1] {
                    let uv = p
                        .curve
                        .evaluate(a)
                        .map_err(|_| Error::InvalidTopology("pcurve求值失败"))?;
                    close(
                        plane.evaluate(uv[0], uv[1]),
                        evaluate_curve(&edge.curve, a),
                        tolerance,
                    )?;
                }
            }
            SurfaceGeometry::CurveExtrusion { profile, direction } => {
                wall(edge, &p.curve, profile, *direction, tolerance).inspect_err(|_error| {
                    #[cfg(feature = "std")]
                    if crate::exact_boolean_trace::enabled() {
                        let kind = match &p.curve {
                            ParametricCurve2D::Line { .. } => "Line",
                            ParametricCurve2D::CircularArc { .. } => "CircularArc",
                            ParametricCurve2D::EllipseArc { .. } => "EllipseArc",
                            ParametricCurve2D::Nurbs { .. } => "Nurbs",
                            ParametricCurve2D::AdaptivePolyline { .. } => "AdaptivePolyline",
                        };
                        let samples = match &p.curve {
                            ParametricCurve2D::AdaptivePolyline { parameters, points, max_deviation } =>
                                Some((parameters.len(), points.len(), *max_deviation,
                                    parameters.first(), parameters.last(), points.first(), points.last())),
                            _ => None,
                        };
                        eprintln!("XOR_DIRECT_ANALYTIC_WALL_REJECT face={:?} loop={:?} slot={} edge={:?} native={:?} native_bits={:?} edge_curve={:?} profile={:?} extrusion={:?} pcurve_kind={kind} pcurve_range={:?} samples={samples:?} start_uv={:?} end_uv={:?} tolerance={tolerance:?} error={_error:?}",
                            face.id, p.loop_id, p.edge_index, edge.id, edge.parameter_range,
                            [edge.parameter_range.0.to_bits(), edge.parameter_range.1.to_bits()],
                            edge.curve, profile, direction, p.parameter_range,
                            p.curve.evaluate(p.parameter_range.0), p.curve.evaluate(p.parameter_range.1));
                    }
                })?
            }
            _ => return Err(Error::UnsupportedGeometry("解析曲面未接通")),
        }
    }
    // 原面域/多边形核负责环闭合及有界面积审计；离散仅是验证投影，不进入作者表。
    for face in &t.faces {
        let parameter_tolerance = match face.surface {
            SurfaceGeometry::Plane(p) => PlanarCoordinates::try_new(p, tolerance)
                .map_err(Error::PlanarCoordinates)?
                .parameter_tolerance()
                .map_err(Error::PlanarCoordinates)?,
            _ => tolerance,
        };
        domain(t, face.id, parameter_tolerance)?;
    }
    Ok(())
}
pub(in crate::direct_body_source) fn wall(
    e: &rcmg_topo::BRepEdge,
    p: &ParametricCurve2D,
    profile: &CurveGeometry,
    d: rcmg_core::XYZ<f32>,
    tolerance: f32,
) -> Result<(), Error> {
    let ParametricCurve2D::Line { origin, direction } = *p else {
        return Err(Error::UnsupportedGeometry("圆弧拉伸侧壁只接受Line参数边"));
    };
    match &e.curve {
        CurveGeometry::Line { .. } if direction[0] == 0. => {
            for a in [e.parameter_range.0, e.parameter_range.1] {
                let uv = [origin[0] + direction[0] * a, origin[1] + direction[1] * a];
                close(
                    evaluate_curve(profile, uv[0]) + d * uv[1],
                    evaluate_curve(&e.curve, a),
                    tolerance,
                )?;
            }
        }
        CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction,
            radius,
            start_angle,
            end_angle,
        } if origin[0] == 0. && direction[0] == 1. && direction[1] == 0. => {
            let CurveGeometry::CircularArc {
                center: c,
                normal: n,
                reference_direction: x,
                radius: r,
                start_angle: a,
                end_angle: b,
            } = profile
            else {
                return Err(Error::UnsupportedGeometry("侧壁支撑不是CircularArc"));
            };
            if normal != n
                || reference_direction != x
                || radius != r
                || start_angle != a
                || end_angle != b
            {
                return Err(Error::UnsupportedGeometry("圆弧侧壁支撑系数不一致"));
            }
            close(*center, *c + d * origin[1], tolerance)?;
        }
        _ => return Err(Error::UnsupportedGeometry("侧壁边不满足解析等式族")),
    }
    Ok(())
}
fn finite(p: rcmg_core::XYZ<f32>) -> bool {
    [p.x, p.y, p.z].into_iter().all(f32::is_finite)
}
fn close(a: rcmg_core::XYZ<f32>, b: rcmg_core::XYZ<f32>, t: f32) -> Result<(), Error> {
    use rcmg_geometry::point_distance::{PointDistanceRelation, classify_point_distance_f32};
    match classify_point_distance_f32(a, b, t) {
        Ok(PointDistanceRelation::Within) => Ok(()),
        _ => Err(Error::InvalidTopology(
            "解析支撑/顶点/pcurve未获距离Within证书",
        )),
    }
}

/// 本版每条UV边是原解析投影或轴向Line；域闭合/交叉/孔仍交给原公共核。
fn domain(t: &BRepTopology, face: rcmg_topo::FaceId, tolerance: f32) -> Result<(), Error> {
    use alloc::vec::Vec;
    use rcmg_mesh::{
        CertifiedF32Boundary, PlanarPolygonVertex, PolygonTriangulationOptions,
        triangulate_planar_polygon_with_boundary,
    };
    let prepared = crate::exact_face_preparation::prepare_tessellated_face_domain(
        t,
        face,
        rcmg_topo::PCurveDomainOptions {
            tolerance,
            max_depth: 16,
        },
    )
    .map_err(|_| Error::InvalidTopology("解析面参数域不闭合或超过细分预算"))?;
    let vertices = |points: &[[f32; 2]]| {
        points
            .iter()
            .map(|p| PlanarPolygonVertex {
                point: [f64::from(p[0]), f64::from(p[1])],
                payload: (),
            })
            .collect::<Vec<_>>()
    };
    // prepare的原采样UV为有限f32，升f64不丢位；此处验证所给离散域，不以Source tol删正微边。
    // pcurve细分/闭合与支撑残差仍用原tolerance；这不替代真实有理区域的面积或身份证书。
    let triangles = triangulate_planar_polygon_with_boundary::<CertifiedF32Boundary, _>(
        &vertices(prepared.outer_points()),
        &prepared.hole_points().map(vertices).collect::<Vec<_>>(),
        PolygonTriangulationOptions {
            distance_tolerance: f64::from(tolerance),
        },
    )
    .map_err(Error::Polygon)?;
    if triangles.is_empty() {
        return Err(Error::InvalidTopology("解析面参数域退化"));
    }
    Ok(())
}
