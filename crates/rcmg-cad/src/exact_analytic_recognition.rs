//! 从标准 B-Rep 拓扑识别常用闭合解析实体。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;
use rcmg_surface::{ConicalSurface, CylindricalSurface, SphericalSurface, ToroidalSurface};
use rcmg_topo::{BRepTopology, EdgeOrientation, FaceId, SurfaceGeometry};

use crate::ExactAnalyticSolid;

/// 解析实体边界面的语义角色。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnalyticFaceRole {
    /// 球面或环面的完整边界片。
    ClosedSurface,
    /// 圆柱或圆锥侧面。
    Lateral,
    /// 最小轴向参数封盖。
    MinimumCap,
    /// 最大轴向参数封盖。
    MaximumCap,
}

/// 一个已识别面的角色记录。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecognizedAnalyticFace {
    /// B-Rep 面 ID。
    pub face_id: FaceId,
    /// 解析语义角色。
    pub role: AnalyticFaceRole,
}

/// 已从 B-Rep 证明成立的解析实体。
#[derive(Debug, Clone, PartialEq)]
pub struct RecognizedAnalyticSolid {
    /// 解析实体参数。
    pub solid: ExactAnalyticSolid,
    /// 外壳全部面的角色。
    pub faces: Vec<RecognizedAnalyticFace>,
}

/// 解析实体识别错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnalyticRecognitionError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// Solid、Shell、Face、Loop、Edge 或 Vertex 引用失效。
    InvalidTopology,
    /// 壳体开放或实体包含内壳。
    UnsupportedShell,
    /// 看似解析实体但参数不一致。
    InconsistentSurface,
    /// 封盖位置或轴向范围不一致。
    InvalidCaps,
}

impl fmt::Display for AnalyticRecognitionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidTolerance => "解析实体识别容差必须是有限正数",
            Self::InvalidTopology => "解析实体识别遇到失效拓扑引用",
            Self::UnsupportedShell => "解析实体识别只接受闭合单外壳实体",
            Self::InconsistentSurface => "解析实体边界曲面参数不一致",
            Self::InvalidCaps => "解析实体封盖位置或轴向范围不一致",
        };
        formatter.write_str(message)
    }
}

/// 尝试识别一个 B-Rep 实体；不属于支持集合时返回 `None`。
pub fn recognize_analytic_solid(
    topology: &BRepTopology,
    solid_index: usize,
    tolerance: f32,
) -> Result<Option<RecognizedAnalyticSolid>, AnalyticRecognitionError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(AnalyticRecognitionError::InvalidTolerance);
    }
    let solid = topology
        .solids
        .get(solid_index)
        .ok_or(AnalyticRecognitionError::InvalidTopology)?;
    if !solid.inner_shells.is_empty() {
        return Err(AnalyticRecognitionError::UnsupportedShell);
    }
    let shell = topology
        .shells
        .get(solid.outer_shell.0)
        .ok_or(AnalyticRecognitionError::InvalidTopology)?;
    if !shell.closed || shell.faces.is_empty() {
        return Err(AnalyticRecognitionError::UnsupportedShell);
    }
    let surfaces = shell
        .faces
        .iter()
        .map(|face_id| {
            topology
                .faces
                .get(face_id.0)
                .map(|face| &face.surface)
                .ok_or(AnalyticRecognitionError::InvalidTopology)
        })
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(first) = surfaces.iter().find_map(|surface| {
        if let SurfaceGeometry::Sphere(value) = surface {
            Some(*value)
        } else {
            None
        }
    }) {
        return recognize_sphere(shell.faces.as_slice(), &surfaces, first, tolerance);
    }
    if let Some(first) = surfaces.iter().find_map(|surface| {
        if let SurfaceGeometry::Torus(value) = surface {
            Some(*value)
        } else {
            None
        }
    }) {
        return recognize_torus(shell.faces.as_slice(), &surfaces, first, tolerance);
    }
    if let Some(first) = surfaces.iter().find_map(|surface| {
        if let SurfaceGeometry::Cylinder(value) = surface {
            Some(*value)
        } else {
            None
        }
    }) {
        return recognize_cylinder(
            topology,
            shell.faces.as_slice(),
            &surfaces,
            first,
            tolerance,
        );
    }
    if let Some(first) = surfaces.iter().find_map(|surface| {
        if let SurfaceGeometry::Cone(value) = surface {
            Some(*value)
        } else {
            None
        }
    }) {
        return recognize_cone(
            topology,
            shell.faces.as_slice(),
            &surfaces,
            first,
            tolerance,
        );
    }
    Ok(None)
}

fn recognize_sphere(
    face_ids: &[FaceId],
    surfaces: &[&SurfaceGeometry],
    sphere: SphericalSurface<f32>,
    tolerance: f32,
) -> Result<Option<RecognizedAnalyticSolid>, AnalyticRecognitionError> {
    if surfaces.iter().any(|surface| !matches!(surface, SurfaceGeometry::Sphere(value)
        if near_point(value.center, sphere.center, tolerance) && near(value.radius, sphere.radius, tolerance)))
    {
        return Err(AnalyticRecognitionError::InconsistentSurface);
    }
    Ok(Some(RecognizedAnalyticSolid {
        solid: ExactAnalyticSolid::Sphere(sphere),
        faces: face_ids
            .iter()
            .map(|face_id| RecognizedAnalyticFace {
                face_id: *face_id,
                role: AnalyticFaceRole::ClosedSurface,
            })
            .collect(),
    }))
}

fn recognize_torus(
    face_ids: &[FaceId],
    surfaces: &[&SurfaceGeometry],
    torus: ToroidalSurface<f32>,
    tolerance: f32,
) -> Result<Option<RecognizedAnalyticSolid>, AnalyticRecognitionError> {
    if surfaces.iter().any(|surface| {
        !matches!(surface, SurfaceGeometry::Torus(value)
        if near_point(value.center, torus.center, tolerance)
            && parallel(value.axis, torus.axis, tolerance)
            && near(value.major_radius, torus.major_radius, tolerance)
            && near(value.minor_radius, torus.minor_radius, tolerance))
    }) {
        return Err(AnalyticRecognitionError::InconsistentSurface);
    }
    Ok(Some(RecognizedAnalyticSolid {
        solid: ExactAnalyticSolid::Torus(torus),
        faces: face_ids
            .iter()
            .map(|face_id| RecognizedAnalyticFace {
                face_id: *face_id,
                role: AnalyticFaceRole::ClosedSurface,
            })
            .collect(),
    }))
}

fn recognize_cylinder(
    topology: &BRepTopology,
    face_ids: &[FaceId],
    surfaces: &[&SurfaceGeometry],
    cylinder: CylindricalSurface<f32>,
    tolerance: f32,
) -> Result<Option<RecognizedAnalyticSolid>, AnalyticRecognitionError> {
    let axis = cylinder.axis.normalize();
    let (minimum, maximum) = axial_bounds(topology, face_ids, cylinder.origin, axis)?;
    let mut faces = Vec::new();
    let mut caps = 0;
    for (face_id, surface) in face_ids.iter().zip(surfaces) {
        let role = match surface {
            SurfaceGeometry::Cylinder(value)
                if near_point(value.origin, cylinder.origin, tolerance)
                    && parallel(value.axis, cylinder.axis, tolerance)
                    && near(value.radius, cylinder.radius, tolerance) =>
            {
                AnalyticFaceRole::Lateral
            }
            SurfaceGeometry::Plane(_) => {
                caps += 1;
                cap_role(
                    topology,
                    *face_id,
                    cylinder.origin,
                    axis,
                    minimum,
                    maximum,
                    tolerance,
                )?
            }
            _ => return Err(AnalyticRecognitionError::InconsistentSurface),
        };
        faces.push(RecognizedAnalyticFace {
            face_id: *face_id,
            role,
        });
    }
    if caps != 2 {
        return Err(AnalyticRecognitionError::InvalidCaps);
    }
    Ok(Some(RecognizedAnalyticSolid {
        solid: ExactAnalyticSolid::FiniteCylinder {
            surface: cylinder,
            minimum,
            maximum,
        },
        faces,
    }))
}

fn recognize_cone(
    topology: &BRepTopology,
    face_ids: &[FaceId],
    surfaces: &[&SurfaceGeometry],
    cone: ConicalSurface<f32>,
    tolerance: f32,
) -> Result<Option<RecognizedAnalyticSolid>, AnalyticRecognitionError> {
    let axis = cone.axis.normalize();
    let (minimum, maximum) = axial_bounds(topology, face_ids, cone.apex, axis)?;
    if minimum < -tolerance {
        return Ok(None);
    }
    let mut faces = Vec::new();
    let mut caps = 0;
    for (face_id, surface) in face_ids.iter().zip(surfaces) {
        let role = match surface {
            SurfaceGeometry::Cone(value)
                if near_point(value.apex, cone.apex, tolerance)
                    && parallel(value.axis, cone.axis, tolerance)
                    && near(value.half_angle, cone.half_angle, tolerance) =>
            {
                AnalyticFaceRole::Lateral
            }
            SurfaceGeometry::Plane(_) => {
                caps += 1;
                cap_role(
                    topology, *face_id, cone.apex, axis, minimum, maximum, tolerance,
                )?
            }
            _ => return Err(AnalyticRecognitionError::InconsistentSurface),
        };
        faces.push(RecognizedAnalyticFace {
            face_id: *face_id,
            role,
        });
    }
    let expected_caps = if minimum.abs() <= tolerance { 1 } else { 2 };
    if caps != expected_caps {
        return Err(AnalyticRecognitionError::InvalidCaps);
    }
    Ok(Some(RecognizedAnalyticSolid {
        solid: ExactAnalyticSolid::ConeFrustum {
            surface: cone,
            minimum_height: minimum.max(0.0),
            maximum_height: maximum,
        },
        faces,
    }))
}

fn axial_bounds(
    topology: &BRepTopology,
    face_ids: &[FaceId],
    origin: XYZ<f32>,
    axis: XYZ<f32>,
) -> Result<(f32, f32), AnalyticRecognitionError> {
    let mut minimum = f32::INFINITY;
    let mut maximum = f32::NEG_INFINITY;
    for face_id in face_ids {
        for point in face_points(topology, *face_id)? {
            let value = (point - origin).dot(axis);
            minimum = minimum.min(value);
            maximum = maximum.max(value);
        }
    }
    if !minimum.is_finite() || !maximum.is_finite() || minimum >= maximum {
        Err(AnalyticRecognitionError::InvalidCaps)
    } else {
        Ok((minimum, maximum))
    }
}

fn cap_role(
    topology: &BRepTopology,
    face_id: FaceId,
    origin: XYZ<f32>,
    axis: XYZ<f32>,
    minimum: f32,
    maximum: f32,
    tolerance: f32,
) -> Result<AnalyticFaceRole, AnalyticRecognitionError> {
    let values = face_points(topology, face_id)?
        .into_iter()
        .map(|point| (point - origin).dot(axis))
        .collect::<Vec<_>>();
    if values
        .iter()
        .all(|value| (*value - minimum).abs() <= tolerance)
    {
        Ok(AnalyticFaceRole::MinimumCap)
    } else if values
        .iter()
        .all(|value| (*value - maximum).abs() <= tolerance)
    {
        Ok(AnalyticFaceRole::MaximumCap)
    } else {
        Err(AnalyticRecognitionError::InvalidCaps)
    }
}

fn face_points(
    topology: &BRepTopology,
    face_id: FaceId,
) -> Result<Vec<XYZ<f32>>, AnalyticRecognitionError> {
    let face = topology
        .faces
        .get(face_id.0)
        .ok_or(AnalyticRecognitionError::InvalidTopology)?;
    let loop_item = topology
        .loops
        .get(face.outer_loop.0)
        .ok_or(AnalyticRecognitionError::InvalidTopology)?;
    loop_item
        .edges
        .iter()
        .map(|occurrence| {
            let edge = topology
                .edges
                .get(occurrence.edge_id.0)
                .ok_or(AnalyticRecognitionError::InvalidTopology)?;
            let vertex_id = match occurrence.orientation {
                EdgeOrientation::Forward => edge.start_vertex,
                EdgeOrientation::Reversed => edge.end_vertex,
            };
            topology
                .vertices
                .get(vertex_id.0)
                .map(|vertex| vertex.point)
                .ok_or(AnalyticRecognitionError::InvalidTopology)
        })
        .collect()
}

fn near(first: f32, second: f32, tolerance: f32) -> bool {
    (first - second).abs() <= tolerance
}

fn near_point(first: XYZ<f32>, second: XYZ<f32>, tolerance: f32) -> bool {
    (first - second).length() <= tolerance
}

fn parallel(first: XYZ<f32>, second: XYZ<f32>, tolerance: f32) -> bool {
    first.normalize().cross(second.normalize()).length() <= tolerance
}
