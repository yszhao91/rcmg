//! 凸平面 B-Rep 的闭合等厚精确抽壳内核。

mod opening;

extern crate alloc;

use alloc::{boxed::Box, format, string::String, vec::Vec};
use rcmg_topo::{BRepTopology, FaceId, FaceOrientation};

use crate::{
    ExactConvexHalfspace, ExactConvexIntersection, ExactConvexSolid, ExactFeatureCapabilities,
    ExactFeatureDefinition, ExactFeatureError, ExactFeatureKernel, ExactFeatureKernelResult,
    ExactFeatureKind, ExactFeatureRegistry, ExactOffsetJoin, ExactShellPlacement,
    ExactSubshapeEvolution, ExactSubshapeReference, append_brep, brep_from_convex_solid,
    convex_solids_from_brep, rebuild_convex_solid_from_halfspaces,
};

/// 凸平面实体的闭合等厚抽壳内核。
pub struct ExactConvexShellKernel {
    tolerance: f32,
}

impl ExactConvexShellKernel {
    /// 使用给定容差创建特征内核或空注册表。
    pub fn new(tolerance: f32) -> Result<Self, ExactFeatureError> {
        if !tolerance.is_finite() || tolerance <= 0.0 {
            Err(ExactFeatureError::InvalidInput)
        } else {
            Ok(Self { tolerance })
        }
    }
}

impl ExactFeatureKernel for ExactConvexShellKernel {
    fn kind(&self) -> ExactFeatureKind {
        ExactFeatureKind::Shell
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
        let ExactFeatureDefinition::Shell(definition) = definition else {
            return Err(ExactFeatureError::InvalidInput);
        };
        if definition.join != ExactOffsetJoin::Intersection {
            return Err(kernel(
                "SHELL_JOIN_CAPABILITY",
                "凸平面抽壳内核仅支持偏置面求交连接",
            ));
        }
        let solids = convex_solids_from_brep(input, "feature-input", self.tolerance)
            .map_err(|error| kernel_display("SHELL_INPUT", error))?;
        if solids.len() != 1 {
            return Err(kernel(
                "SHELL_MULTI_SOLID",
                "凸抽壳要求输入恰好包含一个实体",
            ));
        }
        let original = &solids[0];
        let (outer, cavity, generated_side) = shell_boundaries(
            original,
            definition.thickness,
            definition.placement,
            self.tolerance,
        )?;
        if !definition.removed_faces.is_empty() {
            let removed_faces = opening::resolve_removed_faces(input, &definition.removed_faces)?;
            return opening::open_shell(input, &outer, &cavity, &removed_faces, self.tolerance);
        }
        let outer_brep = brep_from_convex_solid(&outer, self.tolerance)
            .map_err(|error| kernel_display("SHELL_OUTER_BREP", error))?;
        let inner_brep = brep_from_convex_solid(&cavity, self.tolerance)
            .map_err(|error| kernel_display("SHELL_INNER_BREP", error))?;
        let outer_shell = outer_brep
            .topology
            .solids
            .first()
            .ok_or_else(|| kernel("SHELL_OUTER_SOLID", "抽壳外边界缺少实体"))?
            .outer_shell;
        let mut topology = outer_brep.topology;
        let inner_append = append_brep(&mut topology, &inner_brep.topology);
        let inner_shell = *inner_append
            .shells
            .first()
            .ok_or_else(|| kernel("SHELL_INNER_SOLID", "抽壳空腔边界缺少壳"))?;
        for face_id in &inner_append.faces {
            topology.faces[face_id.0].orientation = match topology.faces[face_id.0].orientation {
                FaceOrientation::Forward => FaceOrientation::Reversed,
                FaceOrientation::Reversed => FaceOrientation::Forward,
            };
        }
        topology.solids.clear();
        let solid_index = topology.add_solid(outer_shell);
        topology.solids[solid_index].add_inner_shell(inner_shell);
        if topology.validate().is_err() {
            return Err(ExactFeatureError::InvalidResultTopology);
        }
        let modified = shape_history(
            input,
            &topology,
            &outer_brep.face_sources,
            &inner_brep.face_sources,
            &inner_append.faces,
            self.tolerance,
        )?;
        let generated = generated_faces(
            &topology,
            generated_side,
            outer_brep.face_sources.len(),
            &inner_append.faces,
            self.tolerance,
        )?;
        Ok(ExactFeatureKernelResult {
            topology,
            modified,
            generated,
            deleted: Vec::new(),
            diagnostics: Vec::new(),
            audit: None,
        })
    }
}

/// 向精确特征注册表安装凸平面闭合抽壳内核。
pub fn register_exact_convex_shell_kernel(
    registry: &mut ExactFeatureRegistry,
    tolerance: f32,
) -> Result<(), ExactFeatureError> {
    registry.register(Box::new(ExactConvexShellKernel::new(tolerance)?))
}

#[derive(Clone, Copy)]
enum BoundarySide {
    Outer,
    Inner,
    Both,
}

fn shell_boundaries(
    original: &ExactConvexSolid,
    thickness: f32,
    placement: ExactShellPlacement,
    tolerance: f32,
) -> Result<(ExactConvexSolid, ExactConvexSolid, BoundarySide), ExactFeatureError> {
    match placement {
        ExactShellPlacement::Inward => Ok((
            original.clone(),
            offset_solid(original, -thickness, tolerance)?,
            BoundarySide::Inner,
        )),
        ExactShellPlacement::Outward => Ok((
            offset_solid(original, thickness, tolerance)?,
            original.clone(),
            BoundarySide::Outer,
        )),
        ExactShellPlacement::MidPlane => Ok((
            offset_solid(original, thickness * 0.5, tolerance)?,
            offset_solid(original, -thickness * 0.5, tolerance)?,
            BoundarySide::Both,
        )),
    }
}

fn offset_solid(
    solid: &ExactConvexSolid,
    distance: f32,
    tolerance: f32,
) -> Result<ExactConvexSolid, ExactFeatureError> {
    let halfspaces = solid
        .faces
        .iter()
        .map(|face| ExactConvexHalfspace {
            source_names: face.source_names.clone(),
            plane: crate::ExactPlane {
                origin: face.boundary.plane.origin + face.boundary.plane.normal * distance,
                normal: face.boundary.plane.normal,
                offset: face.boundary.plane.offset + distance,
            },
        })
        .collect::<Vec<_>>();
    match rebuild_convex_solid_from_halfspaces(&halfspaces, tolerance)
        .map_err(|error| kernel_display("SHELL_OFFSET", error))?
    {
        ExactConvexIntersection::Solid(value) => Ok(value),
        ExactConvexIntersection::Empty | ExactConvexIntersection::LowerDimensional => {
            Err(kernel("SHELL_THICKNESS", "抽壳厚度导致偏置实体为空或降维"))
        }
    }
}

fn shape_history(
    input: &BRepTopology,
    output: &BRepTopology,
    outer_sources: &[Vec<String>],
    inner_sources: &[Vec<String>],
    inner_faces: &[FaceId],
    tolerance: f32,
) -> Result<Vec<ExactSubshapeEvolution>, ExactFeatureError> {
    input
        .faces
        .iter()
        .map(|face| {
            let source = format!("feature-input/face/{}", face.id.0);
            let mut results = outer_sources
                .iter()
                .enumerate()
                .filter(|(_, names)| names.contains(&source))
                .map(|(index, _)| {
                    ExactSubshapeReference::face(output, FaceId(index), tolerance)
                        .map_err(ExactFeatureError::Selection)
                })
                .collect::<Result<Vec<_>, _>>()?;
            results.extend(
                inner_sources
                    .iter()
                    .enumerate()
                    .filter(|(_, names)| names.contains(&source))
                    .map(|(index, _)| {
                        ExactSubshapeReference::face(output, inner_faces[index], tolerance)
                            .map_err(ExactFeatureError::Selection)
                    })
                    .collect::<Result<Vec<_>, _>>()?,
            );
            Ok(ExactSubshapeEvolution {
                source: ExactSubshapeReference::face(input, face.id, tolerance)
                    .map_err(ExactFeatureError::Selection)?,
                results,
            })
        })
        .collect()
}

fn generated_faces(
    topology: &BRepTopology,
    side: BoundarySide,
    outer_face_count: usize,
    inner_faces: &[FaceId],
    tolerance: f32,
) -> Result<Vec<ExactSubshapeReference>, ExactFeatureError> {
    match side {
        BoundarySide::Outer => (0..outer_face_count)
            .map(|index| {
                ExactSubshapeReference::face(topology, FaceId(index), tolerance)
                    .map_err(ExactFeatureError::Selection)
            })
            .collect(),
        BoundarySide::Inner => inner_faces
            .iter()
            .copied()
            .map(|face_id| {
                ExactSubshapeReference::face(topology, face_id, tolerance)
                    .map_err(ExactFeatureError::Selection)
            })
            .collect(),
        BoundarySide::Both => {
            let mut result = (0..outer_face_count)
                .map(|index| {
                    ExactSubshapeReference::face(topology, FaceId(index), tolerance)
                        .map_err(ExactFeatureError::Selection)
                })
                .collect::<Result<Vec<_>, _>>()?;
            result.extend(
                inner_faces
                    .iter()
                    .copied()
                    .map(|face_id| {
                        ExactSubshapeReference::face(topology, face_id, tolerance)
                            .map_err(ExactFeatureError::Selection)
                    })
                    .collect::<Result<Vec<_>, _>>()?,
            );
            Ok(result)
        }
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
