//! STEP Part 21 确定性文本写出器。

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use super::{StepEntity, StepFile};

impl StepFile {
    /// 导出为 STEP 格式字符串
    pub fn export(&self) -> String {
        let mut output = String::new();

        // STEP 文件头
        output.push_str("ISO-10303-21;\n");
        output.push_str("HEADER;\n");
        output.push_str("FILE_DESCRIPTION(('STEP AP203'),'2;1');\n");
        output.push_str("FILE_NAME('exported.stp','2024-01-01T00:00:00',(''),(''),'','','');\n");
        output.push_str("FILE_SCHEMA(('CONFIG_CONTROL_DESIGN'));\n");
        output.push_str("ENDSEC;\n");

        // DATA 部分
        output.push_str("DATA;\n");

        // 按 ID 顺序导出所有实体
        for (id, entity) in &self.entities {
            output.push_str(&format!("#{} = ", id));
            output.push_str(&self.export_entity(entity));
            output.push_str(";\n");
        }

        output.push_str("ENDSEC;\n");
        output.push_str("END-ISO-10303-21;\n");

        output
    }

    /// 导出单个实体
    fn export_entity(&self, entity: &StepEntity) -> String {
        match entity {
            StepEntity::CartesianPoint { name, coords } => {
                format!(
                    "CARTESIAN_POINT('{}',({},{},{}))",
                    name, coords.x, coords.y, coords.z
                )
            }

            StepEntity::Direction { name, dir } => {
                format!("DIRECTION('{}',({},{},{}))", name, dir.x, dir.y, dir.z)
            }

            StepEntity::Vector {
                name,
                direction,
                magnitude,
            } => {
                format!("VECTOR('{}',#{},{})", name, direction, magnitude)
            }

            StepEntity::Line {
                name,
                point,
                direction,
            } => {
                format!("LINE('{}',#{},#{})", name, point, direction)
            }

            StepEntity::Circle { name, axis, radius } => {
                format!("CIRCLE('{}',#{},{})", name, axis, radius)
            }

            StepEntity::Axis2Placement3D {
                name,
                location,
                axis,
                ref_direction,
            } => {
                let axis_str = axis
                    .map(|id| format!("#{}", id))
                    .unwrap_or_else(|| "$".to_string());
                let ref_str = ref_direction
                    .map(|id| format!("#{}", id))
                    .unwrap_or_else(|| "$".to_string());
                format!(
                    "AXIS2_PLACEMENT_3D('{}',#{},{},{})",
                    name, location, axis_str, ref_str
                )
            }

            StepEntity::Plane { name, position } => {
                format!("PLANE('{}',#{})", name, position)
            }

            StepEntity::CylindricalSurface {
                name,
                position,
                radius,
            } => {
                format!("CYLINDRICAL_SURFACE('{}',#{},{})", name, position, radius)
            }

            StepEntity::ConicalSurface {
                name,
                position,
                radius,
                semi_angle,
            } => {
                format!(
                    "CONICAL_SURFACE('{}',#{},{},{})",
                    name, position, radius, semi_angle
                )
            }

            StepEntity::SphericalSurface {
                name,
                position,
                radius,
            } => {
                format!("SPHERICAL_SURFACE('{}',#{},{})", name, position, radius)
            }

            StepEntity::ToroidalSurface {
                name,
                position,
                major_radius,
                minor_radius,
            } => {
                format!(
                    "TOROIDAL_SURFACE('{}',#{},{},{})",
                    name, position, major_radius, minor_radius
                )
            }

            StepEntity::BSplineCurve {
                name,
                degree,
                control_points,
                knots,
                multiplicities,
            } => {
                let cp_refs = control_points
                    .iter()
                    .map(|id| format!("#{}", id))
                    .collect::<Vec<_>>()
                    .join(",");
                let mults = multiplicities
                    .iter()
                    .map(|m| m.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                let knot_vals = knots
                    .iter()
                    .map(|k| k.to_string())
                    .collect::<Vec<_>>()
                    .join(",");

                format!(
                    "B_SPLINE_CURVE_WITH_KNOTS('{}',{},({}),.UNSPECIFIED.,.F.,.F.,({}),({}),{})",
                    name, degree, cp_refs, mults, knot_vals, ".UNSPECIFIED."
                )
            }

            StepEntity::BSplineSurface {
                name,
                u_degree,
                v_degree,
                control_points,
                u_knots,
                v_knots,
                u_multiplicities,
                v_multiplicities,
            } => {
                let cp_2d = control_points
                    .iter()
                    .map(|row| {
                        let refs = row
                            .iter()
                            .map(|id| format!("#{}", id))
                            .collect::<Vec<_>>()
                            .join(",");
                        format!("({})", refs)
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                let u_mults = u_multiplicities
                    .iter()
                    .map(|m| m.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                let v_mults = v_multiplicities
                    .iter()
                    .map(|m| m.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                let u_knot_vals = u_knots
                    .iter()
                    .map(|k| k.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                let v_knot_vals = v_knots
                    .iter()
                    .map(|k| k.to_string())
                    .collect::<Vec<_>>()
                    .join(",");

                format!(
                    "B_SPLINE_SURFACE_WITH_KNOTS('{}',{},{},({}),.UNSPECIFIED.,.F.,.F.,.F.,({}),({}),({}),({}),{})",
                    name,
                    u_degree,
                    v_degree,
                    cp_2d,
                    u_mults,
                    v_mults,
                    u_knot_vals,
                    v_knot_vals,
                    ".UNSPECIFIED."
                )
            }

            StepEntity::VertexPoint { name, point } => {
                format!("VERTEX_POINT('{}',#{})", name, point)
            }

            StepEntity::EdgeCurve {
                name,
                start_vertex,
                end_vertex,
                curve,
                same_sense,
            } => {
                format!(
                    "EDGE_CURVE('{}',#{},#{},#{},{})",
                    name,
                    start_vertex,
                    end_vertex,
                    curve,
                    if *same_sense { ".T." } else { ".F." }
                )
            }

            StepEntity::OrientedEdge {
                name,
                edge,
                orientation,
            } => {
                format!(
                    "ORIENTED_EDGE('{}',*,*,#{},{})",
                    name,
                    edge,
                    if *orientation { ".T." } else { ".F." }
                )
            }

            StepEntity::EdgeLoop { name, edges } => {
                let edge_refs = edges
                    .iter()
                    .map(|id| format!("#{}", id))
                    .collect::<Vec<_>>()
                    .join(",");
                format!("EDGE_LOOP('{}',({}))", name, edge_refs)
            }

            StepEntity::FaceBound {
                name,
                bound,
                orientation,
            } => {
                format!(
                    "FACE_BOUND('{}',#{},{})",
                    name,
                    bound,
                    if *orientation { ".T." } else { ".F." }
                )
            }

            StepEntity::FaceOuterBound {
                name,
                bound,
                orientation,
            } => {
                format!(
                    "FACE_OUTER_BOUND('{}',#{},{})",
                    name,
                    bound,
                    if *orientation { ".T." } else { ".F." }
                )
            }

            StepEntity::AdvancedFace {
                name,
                bounds,
                surface,
                same_sense,
            } => {
                let bound_refs = bounds
                    .iter()
                    .map(|id| format!("#{}", id))
                    .collect::<Vec<_>>()
                    .join(",");
                format!(
                    "ADVANCED_FACE('{}',({}),#{},{})",
                    name,
                    bound_refs,
                    surface,
                    if *same_sense { ".T." } else { ".F." }
                )
            }

            StepEntity::ClosedShell { name, faces } => {
                let face_refs = faces
                    .iter()
                    .map(|id| format!("#{}", id))
                    .collect::<Vec<_>>()
                    .join(",");
                format!("CLOSED_SHELL('{}',({}))", name, face_refs)
            }

            StepEntity::OpenShell { name, faces } => {
                let face_refs = faces
                    .iter()
                    .map(|id| format!("#{}", id))
                    .collect::<Vec<_>>()
                    .join(",");
                format!("OPEN_SHELL('{}',({}))", name, face_refs)
            }

            StepEntity::ManifoldSolidBrep { name, outer } => {
                format!("MANIFOLD_SOLID_BREP('{}',#{})", name, outer)
            }
        }
    }
}
