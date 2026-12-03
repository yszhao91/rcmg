//! IGES 实体参数记录写出。

use alloc::{format, string::String};

use super::{IgesEntity, IgesFile};

impl IgesFile {
    /// 导出单个实体为参数字符串
    pub(super) fn export_entity(&self, entity: &IgesEntity) -> String {
        match entity {
            IgesEntity::Point { coords, .. } => {
                format!("116,{},{},{};", coords.x, coords.y, coords.z)
            }
            IgesEntity::Line { start, end, .. } => {
                format!(
                    "110,{},{},{},{},{},{};",
                    start.x, start.y, start.z, end.x, end.y, end.z
                )
            }
            IgesEntity::CircularArc {
                center, start, end, ..
            } => {
                format!(
                    "100,0,{},{},{},{},{},{},{};",
                    center.x, center.y, center.z, start.x, start.y, end.x, end.y
                )
            }
            IgesEntity::ConicArc(value) => format!(
                "104,{},{},{},{},{},{},{},{},{},{},{};",
                value.coefficients[0], value.coefficients[1], value.coefficients[2],
                value.coefficients[3], value.coefficients[4], value.coefficients[5],
                value.start.z, value.start.x, value.start.y, value.end.x, value.end.y,
            ),
            IgesEntity::NurbsCurve {
                degree,
                num_control_points,
                control_points,
                weights,
                knots,
                u_min,
                u_max,
                ..
            } => {
                let mut params = format!("126,{},{},0,0,1,0,", num_control_points - 1, degree);

                // 节点向量
                for knot in knots {
                    params.push_str(&format!("{},", knot));
                }

                // 权重
                for weight in weights {
                    params.push_str(&format!("{},", weight));
                }

                // 控制点
                for pt in control_points {
                    params.push_str(&format!("{},{},{},", pt.x, pt.y, pt.z));
                }

                // 参数范围
                params.push_str(&format!("{},{};", u_min, u_max));
                params
            }
            IgesEntity::NurbsSurface {
                u_degree,
                v_degree,
                num_u_control_points,
                num_v_control_points,
                control_points,
                weights,
                u_knots,
                v_knots,
                u_range,
                v_range,
                ..
            } => {
                let mut params = format!(
                    "128,{},{},{},{},0,0,1,0,0,",
                    num_u_control_points - 1,
                    num_v_control_points - 1,
                    u_degree,
                    v_degree
                );

                // U 节点向量
                for knot in u_knots {
                    params.push_str(&format!("{},", knot));
                }

                // V 节点向量
                for knot in v_knots {
                    params.push_str(&format!("{},", knot));
                }

                // 权重网格
                for row in weights {
                    for weight in row {
                        params.push_str(&format!("{},", weight));
                    }
                }

                // 控制点网格
                for row in control_points {
                    for pt in row {
                        params.push_str(&format!("{},{},{},", pt.x, pt.y, pt.z));
                    }
                }

                // 参数范围
                params.push_str(&format!(
                    "{},{},{},{};",
                    u_range.0, u_range.1, v_range.0, v_range.1
                ));
                params
            }
            IgesEntity::Plane {
                a,
                b,
                c,
                d,
                boundary_curve,
                ..
            } => {
                if let Some(boundary) = boundary_curve {
                    format!("108,{},{},{},{},{};", a, b, c, d, boundary)
                } else {
                    format!("108,{},{},{},{};", a, b, c, d)
                }
            }
            IgesEntity::CylindricalSurface {
                axis_point,
                axis_direction,
                radius,
                ..
            } => {
                format!(
                    "192,{},{},{},{},{},{},{};",
                    axis_point.x,
                    axis_point.y,
                    axis_point.z,
                    axis_direction.x,
                    axis_direction.y,
                    axis_direction.z,
                    radius
                )
            }
            IgesEntity::SphericalSurface { center, radius, .. } => {
                format!("196,{},{},{},{};", center.x, center.y, center.z, radius)
            }
            IgesEntity::ConicalSurface {
                apex,
                axis_direction,
                semi_angle,
                ..
            } => {
                format!(
                    "194,{},{},{},{},{},{},{};",
                    apex.x,
                    apex.y,
                    apex.z,
                    axis_direction.x,
                    axis_direction.y,
                    axis_direction.z,
                    semi_angle
                )
            }
            IgesEntity::ToroidalSurface {
                center,
                axis_direction,
                major_radius,
                minor_radius,
                ..
            } => {
                format!(
                    "198,{},{},{},{},{},{},{},{};",
                    center.x,
                    center.y,
                    center.z,
                    axis_direction.x,
                    axis_direction.y,
                    axis_direction.z,
                    major_radius,
                    minor_radius
                )
            }
            IgesEntity::TrimmedParametricSurface {
                surface,
                outer_boundary,
                inner_boundaries,
                ..
            } => {
                let mut params = format!("144,{},{},", surface, outer_boundary);
                params.push_str(&format!("{},", inner_boundaries.len()));
                for boundary in inner_boundaries {
                    params.push_str(&format!("{},", boundary));
                }
                params.push(';');
                params
            }
            IgesEntity::CompositeCurve { curves, .. } => {
                let mut params = format!("102,{},", curves.len());
                for curve in curves {
                    params.push_str(&format!("{},", curve));
                }
                params.push(';');
                params
            }
            IgesEntity::Boundary {
                surface, curves, ..
            } => {
                let mut params = format!("141,{},{},", surface, curves.len());
                for curve in curves {
                    params.push_str(&format!("{},", curve));
                }
                params.push(';');
                params
            }
            IgesEntity::VertexList { vertices, .. } => {
                let mut params = format!("502,{}", vertices.len());
                for vertex in vertices {
                    params.push_str(&format!(",{},{},{}", vertex.x, vertex.y, vertex.z));
                }
                params.push(';');
                params
            }
            IgesEntity::EdgeList { edges, .. } => {
                let mut params = format!("504,{}", edges.len());
                for edge in edges {
                    params.push_str(&format!(
                        ",{},{},{},{},{}", edge.curve, edge.start_vertex_list,
                        edge.start_vertex_index, edge.end_vertex_list, edge.end_vertex_index,
                    ));
                }
                params.push(';');
                params
            }
            IgesEntity::Loop { uses, .. } => {
                let mut params = format!("508,{}", uses.len());
                for usage in uses {
                    params.push_str(&format!(
                        ",{},{},{},{},{}", bool_value(usage.is_vertex), usage.list,
                        usage.index, bool_value(usage.forward), usage.pcurves.len(),
                    ));
                    for pcurve in &usage.pcurves {
                        params.push_str(&format!(
                            ",{},{}", bool_value(pcurve.isoparametric), pcurve.curve,
                        ));
                    }
                }
                params.push(';');
                params
            }
            IgesEntity::Face { surface, outer_loop_first, loops, .. } => {
                let mut params = format!(
                    "510,{},{},{}", surface, loops.len(), bool_value(*outer_loop_first),
                );
                for loop_reference in loops { params.push_str(&format!(",{}", loop_reference)); }
                params.push(';');
                params
            }
            IgesEntity::Shell { faces, .. } => {
                let mut params = format!("514,{}", faces.len());
                for face in faces {
                    params.push_str(&format!(",{},{}", face.face, bool_value(face.forward)));
                }
                params.push(';');
                params
            }
            IgesEntity::ManifoldSolidBrep { outer_shell, void_shells, .. } => {
                let mut params = format!(
                    "186,{},{},{}", outer_shell.shell, bool_value(outer_shell.forward),
                    void_shells.len(),
                );
                for shell in void_shells {
                    params.push_str(&format!(",{},{}", shell.shell, bool_value(shell.forward)));
                }
                params.push(';');
                params
            }
        }
    }
}

fn bool_value(value: bool) -> i32 { if value { 1 } else { 0 } }
