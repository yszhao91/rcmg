//! 凸平面 B-Rep 的等距、双距离和距离角度精确倒角内核。

extern crate alloc;

use alloc::{boxed::Box, format, string::String, vec::Vec};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, EdgeId, FaceId};

use crate::{
    ExactChamferDefinition, ExactChamferMode, ExactConvexSolid, ExactFeatureCapabilities,
    ExactFeatureDefinition, ExactFeatureError, ExactFeatureKernel, ExactFeatureKernelResult,
    ExactFeatureKind, ExactFeatureRegistry, ExactPlane, ExactResolvedSubshape,
    ExactSubshapeEvolution, ExactSubshapeReference, brep_from_convex_solid,
    convex_solids_from_brep, split_convex_solid,
};

/// 基于凸半空间切削的精确倒角内核。
pub struct ExactConvexChamferKernel {
    tolerance: f32,
}

impl ExactConvexChamferKernel {
    /// 创建倒角内核。
    pub fn new(tolerance: f32) -> Result<Self, ExactFeatureError> {
        if !tolerance.is_finite() || tolerance <= 0.0 {
            Err(ExactFeatureError::InvalidInput)
        } else {
            Ok(Self { tolerance })
        }
    }
}

impl ExactFeatureKernel for ExactConvexChamferKernel {
    fn kind(&self) -> ExactFeatureKind {
        ExactFeatureKind::Chamfer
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
        let ExactFeatureDefinition::Chamfer(definition) = definition else {
            return Err(ExactFeatureError::InvalidInput);
        };
        if definition.tangent_propagation {
            return Err(kernel_message(
                "CHAMFER_CAPABILITY",
                "凸平面倒角内核不支持自动切边传播",
            ));
        }
        let solids = convex_solids_from_brep(input, "feature-input", self.tolerance)
            .map_err(|error| kernel_error("CHAMFER_INPUT", error))?;
        if solids.len() != 1 {
            return Err(kernel_message(
                "CHAMFER_MULTI_SOLID",
                "凸倒角内核要求输入恰好包含一个实体",
            ));
        }
        let selected = resolve_edges(input, definition)?;
        let mut cut_planes = Vec::with_capacity(selected.len());
        for (index, edge_id) in selected.iter().copied().enumerate() {
            cut_planes.push(chamfer_plane(
                input,
                &solids[0],
                edge_id,
                definition,
                self.tolerance,
                index,
            )?);
        }
        let mut solid = solids[0].clone();
        let mut cap_sources = Vec::with_capacity(cut_planes.len());
        for (index, plane) in cut_planes.into_iter().enumerate() {
            let source = format!("feature/chamfer/{index}");
            let split = split_convex_solid(&solid, plane, &source, self.tolerance)
                .map_err(|error| kernel_error("CHAMFER_SPLIT", error))?;
            if split.positive.is_none() || split.negative.is_none() {
                return Err(kernel_message(
                    "CHAMFER_SIZE",
                    "倒角尺寸没有有效切入实体或切除了整个实体",
                ));
            }
            solid = split
                .negative
                .ok_or_else(|| kernel_message("CHAMFER_SIZE", "倒角没有保留有效实体"))?;
            cap_sources.push(source);
        }
        let rebuilt = brep_from_convex_solid(&solid, self.tolerance)
            .map_err(|error| kernel_error("CHAMFER_REBUILD", error))?;
        let generated = generated_faces(
            &rebuilt.topology,
            &rebuilt.face_sources,
            &cap_sources,
            self.tolerance,
        )?;
        let modified = modified_faces(
            input,
            &rebuilt.topology,
            &rebuilt.face_sources,
            self.tolerance,
        )?;
        let deleted = definition.edges.clone();
        Ok(ExactFeatureKernelResult {
            topology: rebuilt.topology,
            modified,
            generated,
            deleted,
            diagnostics: Vec::new(),
            audit: None,
        })
    }
}

/// 向精确特征注册表安装凸平面倒角内核。
pub fn register_exact_convex_chamfer_kernel(
    registry: &mut ExactFeatureRegistry,
    tolerance: f32,
) -> Result<(), ExactFeatureError> {
    registry.register(Box::new(ExactConvexChamferKernel::new(tolerance)?))
}

fn resolve_edges(
    topology: &BRepTopology,
    definition: &ExactChamferDefinition,
) -> Result<Vec<EdgeId>, ExactFeatureError> {
    let mut result = Vec::with_capacity(definition.edges.len());
    for reference in &definition.edges {
        let ExactResolvedSubshape::Edge(edge_id) = reference
            .resolve(topology)
            .map_err(ExactFeatureError::Selection)?
        else {
            return Err(ExactFeatureError::InvalidInput);
        };
        if result.contains(&edge_id) {
            return Err(kernel_message(
                "CHAMFER_DUPLICATE_EDGE",
                "倒角选择包含重复边",
            ));
        }
        result.push(edge_id);
    }
    Ok(result)
}

fn chamfer_plane(
    topology: &BRepTopology,
    solid: &ExactConvexSolid,
    edge_id: EdgeId,
    definition: &ExactChamferDefinition,
    tolerance: f32,
    selection_index: usize,
) -> Result<ExactPlane, ExactFeatureError> {
    let edge = topology
        .edges
        .get(edge_id.0)
        .ok_or(ExactFeatureError::InvalidInput)?;
    let start = topology
        .vertices
        .get(edge.start_vertex.0)
        .ok_or(ExactFeatureError::InvalidInput)?
        .point;
    let end = topology
        .vertices
        .get(edge.end_vertex.0)
        .ok_or(ExactFeatureError::InvalidInput)?
        .point;
    let direction = unit(end - start, tolerance)?;
    let mut adjacent = topology
        .faces
        .iter()
        .filter_map(|face| {
            let loop_item = topology.loops.get(face.outer_loop.0)?;
            loop_item
                .edges
                .iter()
                .any(|item| item.edge_id == edge_id)
                .then_some(face.id)
        })
        .collect::<Vec<_>>();
    adjacent.sort_by_key(|face| face.0);
    if adjacent.len() != 2 {
        return Err(kernel_message(
            "CHAMFER_NON_MANIFOLD",
            "倒角边必须恰好邻接两张面",
        ));
    }
    let first_plane = source_plane(solid, adjacent[0])?;
    let second_plane = source_plane(solid, adjacent[1])?;
    let cosine = first_plane.normal.dot(second_plane.normal).clamp(-1.0, 1.0);
    let first_inward = unit(first_plane.normal * cosine - second_plane.normal, tolerance)?;
    let second_inward = unit(second_plane.normal * cosine - first_plane.normal, tolerance)?;
    let angle = first_inward.dot(second_inward).clamp(-1.0, 1.0).acos();
    let (mut first_distance, mut second_distance) = distances(definition.mode, angle)?;
    if definition.flip {
        core::mem::swap(&mut first_distance, &mut second_distance);
    }
    let first_point = start + first_inward * first_distance;
    let second_point = start + second_inward * second_distance;
    let mut plane = ExactPlane::from_frame(
        first_point,
        direction,
        second_point - first_point,
        tolerance,
    )
    .map_err(|error| kernel_error("CHAMFER_PLANE", error))?;
    let centroid = solid_centroid(solid);
    if plane.signed_distance(centroid) > 0.0 {
        plane.normal = -plane.normal;
        plane.offset = -plane.offset;
    }
    if plane.signed_distance(start) <= tolerance {
        return Err(kernel_message(
            "CHAMFER_ORIENTATION",
            &format!("第 {selection_index} 条倒角边无法确定被切除楔体"),
        ));
    }
    Ok(plane)
}

fn distances(mode: ExactChamferMode, dihedral: f32) -> Result<(f32, f32), ExactFeatureError> {
    match mode {
        ExactChamferMode::EqualDistance(value) => Ok((value, value)),
        ExactChamferMode::TwoDistances(first, second) => Ok((first, second)),
        ExactChamferMode::DistanceAngle(distance, angle) => {
            let denominator = (dihedral + angle).sin();
            if denominator.abs() <= f32::EPSILON {
                return Err(kernel_message(
                    "CHAMFER_ANGLE",
                    "距离角度倒角与二面角组合退化",
                ));
            }
            let second = distance * angle.sin() / denominator;
            if !second.is_finite() || second <= 0.0 {
                return Err(kernel_message(
                    "CHAMFER_ANGLE",
                    "距离角度倒角不能产生正的第二距离",
                ));
            }
            Ok((distance, second))
        }
    }
}

fn source_plane(
    solid: &ExactConvexSolid,
    face_id: FaceId,
) -> Result<ExactPlane, ExactFeatureError> {
    let source = format!("feature-input/face/{}", face_id.0);
    solid
        .faces
        .iter()
        .find(|face| face.source_names.contains(&source))
        .map(|face| face.boundary.plane)
        .ok_or_else(|| kernel_message("CHAMFER_FACE_MAP", "倒角边邻接面无法映射到凸半空间"))
}

fn generated_faces(
    topology: &BRepTopology,
    sources: &[Vec<String>],
    caps: &[String],
    tolerance: f32,
) -> Result<Vec<ExactSubshapeReference>, ExactFeatureError> {
    sources
        .iter()
        .enumerate()
        .filter(|(_, names)| names.iter().any(|name| caps.contains(name)))
        .map(|(index, _)| {
            ExactSubshapeReference::face(topology, FaceId(index), tolerance)
                .map_err(ExactFeatureError::Selection)
        })
        .collect()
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
            let source_name = format!("feature-input/face/{}", face.id.0);
            let results = sources
                .iter()
                .enumerate()
                .filter(|(_, names)| names.contains(&source_name))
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

fn solid_centroid(solid: &ExactConvexSolid) -> XYZ<f32> {
    let mut count = 0_usize;
    let sum = solid
        .faces
        .iter()
        .flat_map(|face| face.boundary.vertices.iter())
        .fold(XYZ::ZERO, |sum, point| {
            count += 1;
            sum + *point
        });
    sum / count.max(1) as f32
}

fn unit(value: XYZ<f32>, tolerance: f32) -> Result<XYZ<f32>, ExactFeatureError> {
    if value.length() <= tolerance {
        Err(kernel_message("CHAMFER_DEGENERATE", "倒角几何方向退化"))
    } else {
        Ok(value.normalize())
    }
}

fn kernel_error(code: &str, error: impl core::fmt::Display) -> ExactFeatureError {
    ExactFeatureError::Kernel {
        code: String::from(code),
        message: format!("{error}"),
    }
}
fn kernel_message(code: &str, message: &str) -> ExactFeatureError {
    ExactFeatureError::Kernel {
        code: String::from(code),
        message: String::from(message),
    }
}
