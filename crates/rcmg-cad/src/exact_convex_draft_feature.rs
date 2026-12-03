//! 凸平面 B-Rep 围绕中性线的精确半空间拔模内核。

extern crate alloc;

use alloc::{boxed::Box, format, string::String, vec::Vec};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, FaceId};

use crate::{
    ExactConvexHalfspace, ExactConvexIntersection, ExactDraftNeutral, ExactFeatureCapabilities,
    ExactFeatureDefinition, ExactFeatureError, ExactFeatureKernel, ExactFeatureKernelResult,
    ExactFeatureKind, ExactFeatureRegistry, ExactPlane, ExactResolvedSubshape,
    ExactSubshapeEvolution, ExactSubshapeReference, PlanePlaneIntersection, brep_from_convex_solid,
    convex_solids_from_brep, intersect_planes, rebuild_convex_solid_from_halfspaces,
};

/// 凸平面实体的精确拔模内核。
pub struct ExactConvexDraftKernel {
    tolerance: f32,
}

impl ExactConvexDraftKernel {
    /// 使用给定容差创建特征内核或空注册表。
    pub fn new(tolerance: f32) -> Result<Self, ExactFeatureError> {
        if !tolerance.is_finite() || tolerance <= 0.0 {
            Err(ExactFeatureError::InvalidInput)
        } else {
            Ok(Self { tolerance })
        }
    }
}

impl ExactFeatureKernel for ExactConvexDraftKernel {
    fn kind(&self) -> ExactFeatureKind {
        ExactFeatureKind::Draft
    }

    fn capabilities(&self) -> ExactFeatureCapabilities {
        ExactFeatureCapabilities {
            variable_law: false,
            curvature_continuity: false,
            tangent_propagation: false,
            multi_selection: true,
        }
    }

    fn validation_tolerance(&self) -> f32 {
        self.tolerance
    }

    fn execute(
        &self,
        input: &BRepTopology,
        definition: &ExactFeatureDefinition,
    ) -> Result<ExactFeatureKernelResult, ExactFeatureError> {
        let ExactFeatureDefinition::Draft(definition) = definition else {
            return Err(ExactFeatureError::InvalidInput);
        };
        if definition.tangent_propagation {
            return Err(kernel(
                "DRAFT_CAPABILITY",
                "凸平面拔模内核不支持自动切面传播",
            ));
        }
        let solids = convex_solids_from_brep(input, "feature-input", self.tolerance)
            .map_err(|error| kernel_display("DRAFT_INPUT", error))?;
        if solids.len() != 1 {
            return Err(kernel(
                "DRAFT_MULTI_SOLID",
                "凸拔模要求输入恰好包含一个实体",
            ));
        }
        let selected = resolve_faces(input, &definition.faces)?;
        let neutral = neutral_plane(input, &definition.neutral, &solids[0], self.tolerance)?;
        let pull = unit(
            definition.pull_direction,
            self.tolerance,
            "DRAFT_PULL_DIRECTION",
        )?;
        let mut halfspaces = solids[0]
            .faces
            .iter()
            .map(|face| ExactConvexHalfspace {
                source_names: face.source_names.clone(),
                plane: face.boundary.plane,
            })
            .collect::<Vec<_>>();
        for face_id in &selected {
            let source = format!("feature-input/face/{}", face_id.0);
            let item = halfspaces
                .iter_mut()
                .find(|item| item.source_names.contains(&source))
                .ok_or_else(|| kernel("DRAFT_FACE_MAP", "拔模面无法映射到凸半空间"))?;
            item.plane = drafted_plane(
                item.plane,
                neutral,
                pull,
                definition.angle_radians,
                self.tolerance,
            )?;
        }
        let solid = match rebuild_convex_solid_from_halfspaces(&halfspaces, self.tolerance)
            .map_err(|error| kernel_display("DRAFT_REBUILD", error))?
        {
            ExactConvexIntersection::Solid(value) => value,
            ExactConvexIntersection::Empty | ExactConvexIntersection::LowerDimensional => {
                return Err(kernel("DRAFT_COLLAPSE", "拔模角导致实体为空或降维"));
            }
        };
        let rebuilt = brep_from_convex_solid(&solid, self.tolerance)
            .map_err(|error| kernel_display("DRAFT_BREP", error))?;
        let modified = modified_faces(
            input,
            &rebuilt.topology,
            &rebuilt.face_sources,
            self.tolerance,
        )?;
        Ok(ExactFeatureKernelResult {
            topology: rebuilt.topology,
            modified,
            generated: Vec::new(),
            deleted: Vec::new(),
            diagnostics: Vec::new(),
            audit: None,
        })
    }
}

/// 向精确特征注册表安装凸平面拔模内核。
pub fn register_exact_convex_draft_kernel(
    registry: &mut ExactFeatureRegistry,
    tolerance: f32,
) -> Result<(), ExactFeatureError> {
    registry.register(Box::new(ExactConvexDraftKernel::new(tolerance)?))
}

fn resolve_faces(
    topology: &BRepTopology,
    references: &[ExactSubshapeReference],
) -> Result<Vec<FaceId>, ExactFeatureError> {
    let mut result = Vec::with_capacity(references.len());
    for reference in references {
        let ExactResolvedSubshape::Face(face_id) = reference
            .resolve(topology)
            .map_err(ExactFeatureError::Selection)?
        else {
            return Err(ExactFeatureError::InvalidInput);
        };
        if result.contains(&face_id) {
            return Err(kernel("DRAFT_DUPLICATE_FACE", "拔模选择包含重复面"));
        }
        result.push(face_id);
    }
    Ok(result)
}

fn neutral_plane(
    input: &BRepTopology,
    neutral: &ExactDraftNeutral,
    solid: &crate::ExactConvexSolid,
    tolerance: f32,
) -> Result<ExactPlane, ExactFeatureError> {
    match neutral {
        ExactDraftNeutral::Plane { origin, normal } => {
            let normal = unit(*normal, tolerance, "DRAFT_NEUTRAL_NORMAL")?;
            Ok(ExactPlane {
                origin: *origin,
                normal,
                offset: normal.dot(*origin),
            })
        }
        ExactDraftNeutral::Faces(references) => {
            if references.len() != 1 {
                return Err(kernel("DRAFT_NEUTRAL_FACES", "凸拔模要求唯一中性面"));
            }
            let ExactResolvedSubshape::Face(face_id) = references[0]
                .resolve(input)
                .map_err(ExactFeatureError::Selection)?
            else {
                return Err(ExactFeatureError::InvalidInput);
            };
            let source = format!("feature-input/face/{}", face_id.0);
            solid
                .faces
                .iter()
                .find(|face| face.source_names.contains(&source))
                .map(|face| face.boundary.plane)
                .ok_or_else(|| kernel("DRAFT_NEUTRAL_MAP", "中性面无法映射到凸半空间"))
        }
    }
}

fn drafted_plane(
    face: ExactPlane,
    neutral: ExactPlane,
    pull: XYZ<f32>,
    angle: f32,
    tolerance: f32,
) -> Result<ExactPlane, ExactFeatureError> {
    let line = match intersect_planes(face, neutral, tolerance)
        .map_err(|error| kernel_display("DRAFT_NEUTRAL_INTERSECTION", error))?
    {
        PlanePlaneIntersection::Line(value) => value,
        PlanePlaneIntersection::Coincident | PlanePlaneIntersection::Parallel => {
            return Err(kernel(
                "DRAFT_NEUTRAL_INTERSECTION",
                "拔模面与中性面没有唯一中性线",
            ));
        }
    };
    let magnitude = angle.abs();
    let first = rotate(face.normal, line.direction, magnitude);
    let second = rotate(face.normal, line.direction, -magnitude);
    let normal = if angle >= 0.0 {
        if first.dot(pull) <= second.dot(pull) {
            first
        } else {
            second
        }
    } else if first.dot(pull) >= second.dot(pull) {
        first
    } else {
        second
    };
    if normal.dot(face.normal) <= tolerance {
        return Err(kernel("DRAFT_NORMAL_FLIP", "拔模角导致外向法向翻转"));
    }
    Ok(ExactPlane {
        origin: line.origin,
        normal,
        offset: normal.dot(line.origin),
    })
}

fn modified_faces(
    input: &BRepTopology,
    output: &BRepTopology,
    sources: &[Vec<String>],
    tolerance: f32,
) -> Result<Vec<ExactSubshapeEvolution>, ExactFeatureError> {
    input
        .faces
        .iter()
        .map(|face| {
            let source = format!("feature-input/face/{}", face.id.0);
            let results = sources
                .iter()
                .enumerate()
                .filter(|(_, names)| names.contains(&source))
                .map(|(index, _)| {
                    ExactSubshapeReference::face(output, FaceId(index), tolerance)
                        .map_err(ExactFeatureError::Selection)
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(ExactSubshapeEvolution {
                source: ExactSubshapeReference::face(input, face.id, tolerance)
                    .map_err(ExactFeatureError::Selection)?,
                results,
            })
        })
        .collect()
}

fn rotate(value: XYZ<f32>, axis: XYZ<f32>, angle: f32) -> XYZ<f32> {
    let axis = axis.normalize();
    value * angle.cos()
        + axis.cross(value) * angle.sin()
        + axis * axis.dot(value) * (1.0 - angle.cos())
}
fn unit(value: XYZ<f32>, tolerance: f32, code: &str) -> Result<XYZ<f32>, ExactFeatureError> {
    if value.length() <= tolerance {
        Err(kernel(code, "拔模方向退化"))
    } else {
        Ok(value.normalize())
    }
}
fn kernel(code: &str, message: &str) -> ExactFeatureError {
    ExactFeatureError::Kernel {
        code: String::from(code),
        message: String::from(message),
    }
}
fn kernel_display(code: &str, error: impl core::fmt::Display) -> ExactFeatureError {
    ExactFeatureError::Kernel {
        code: String::from(code),
        message: format!("{error}"),
    }
}
