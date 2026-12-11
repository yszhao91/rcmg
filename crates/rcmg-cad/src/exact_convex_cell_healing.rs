//! 凸布尔单元集合到正则 B-Rep 的边界提取、缝合与实体装配。

extern crate alloc;

use alloc::{
    collections::{BTreeMap, VecDeque},
    format,
    string::String,
    vec,
    vec::Vec,
};
use core::fmt;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeId, EdgeOrientation, FaceOrientation, OrientedEdge,
    SurfaceGeometry,
};

use crate::{
    ConvexPlanarLoop, ExactConvexSolid, ExactSewingError, ExactSewingFace, PlanarSplitError,
    PlanarSplitResult, sew_exact_faces, split_convex_planar_loop,
};
mod shell_assembly;

/// 正则化后的凸单元并集 B-Rep 与逐面来源。
#[derive(Debug, Clone)]
pub(crate) struct HealedConvexCellBrep {
    pub(crate) topology: BRepTopology,
    pub(crate) face_sources: Vec<Vec<String>>,
}

/// 凸单元边界正则化失败原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ConvexCellHealingError {
    InvalidTolerance,
    FaceSplit(PlanarSplitError),
    Sewing(ExactSewingError),
    InvalidResultTopology(String),
    ShellClassification(crate::ExactShellClassifierError),
    ShellAssembly(crate::ExactShellNestingError),
}

impl fmt::Display for ConvexCellHealingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTolerance => formatter.write_str("凸单元修复容差必须是有限正数"),
            Self::FaceSplit(error) => write!(formatter, "凸单元公共界面分片失败: {error}"),
            Self::Sewing(error) => write!(formatter, "凸单元外边界缝合失败: {error}"),
            Self::InvalidResultTopology(details) => {
                write!(formatter, "凸单元正则化结果无效: {details}")
            }
            Self::ShellClassification(error) => {
                write!(formatter, "凸单元边界壳包含分类失败: {error}")
            }
            Self::ShellAssembly(error) => write!(formatter, "凸单元材料与空腔装配失败: {error}"),
        }
    }
}

/// 提取凸单元并集的外边界，移除共享二维界面并装配真实连通 Solid。
pub(crate) fn heal_convex_cell_union(
    cells: &[ExactConvexSolid],
    tolerance: f32,
) -> Result<HealedConvexCellBrep, ConvexCellHealingError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(ConvexCellHealingError::InvalidTolerance);
    }
    if cells.is_empty() {
        return Ok(HealedConvexCellBrep {
            topology: BRepTopology::new(),
            face_sources: Vec::new(),
        });
    }

    let splitters = cells
        .iter()
        .flat_map(|cell| cell.faces.iter().map(|face| face.boundary.plane))
        .collect::<Vec<_>>();
    let mut boundary_faces = Vec::new();
    for (cell_index, cell) in cells.iter().enumerate() {
        for face in &cell.faces {
            let mut fragments = vec![face.boundary.clone()];
            for splitter in &splitters {
                fragments = split_fragments(fragments, *splitter, tolerance)?;
            }
            boundary_faces.extend(fragments.into_iter().filter_map(|boundary| {
                let center = polygon_center(&boundary.vertices);
                (!cells.iter().enumerate().any(|(other_index, other)| {
                    other_index != cell_index
                        && has_material_across_face(other, center, boundary.plane.normal, tolerance)
                }))
                .then(|| ExactSewingFace {
                    source_names: face.source_names.clone(),
                    boundary: boundary.vertices,
                })
            }));
        }
    }

    let sewn =
        sew_exact_faces(&boundary_faces, tolerance).map_err(ConvexCellHealingError::Sewing)?;
    let components = connected_face_components(sewn.faces.len(), &sewn.edges);
    let mut topology = BRepTopology::new();
    let vertices = sewn
        .vertices
        .iter()
        .map(|point| topology.add_vertex(*point))
        .collect::<Vec<_>>();
    let mut edges = BTreeMap::<(usize, usize), EdgeId>::new();
    let mut faces = Vec::with_capacity(sewn.faces.len());
    for (face_index, indices) in sewn.faces.iter().enumerate() {
        let loop_id = topology.add_loop(true);
        for index in 0..indices.len() {
            let start = indices[index];
            let end = indices[(index + 1) % indices.len()];
            let key = (start.min(end), start.max(end));
            let edge_id = *edges.entry(key).or_insert_with(|| {
                topology.add_edge(
                    vertices[key.0],
                    vertices[key.1],
                    CurveGeometry::Line {
                        start: sewn.vertices[key.0],
                        end: sewn.vertices[key.1],
                    },
                    (0.0, 1.0),
                )
            });
            topology.loops[loop_id.0].edges.push(OrientedEdge {
                edge_id,
                orientation: if start < end {
                    EdgeOrientation::Forward
                } else {
                    EdgeOrientation::Reversed
                },
            });
        }
        let origin = sewn.vertices[indices[0]];
        let u = (sewn.vertices[indices[1]] - origin).normalize();
        let normal = polygon_normal(indices, &sewn.vertices)?;
        let v = normal.cross(u);
        let face_id = topology.add_face(
            SurfaceGeometry::Plane(PlaneSurface::new(origin, u, v)),
            loop_id,
        );
        topology.faces[face_id.0].orientation = FaceOrientation::Forward;
        crate::populate_planar_face_pcurves(&mut topology, face_id, origin, u, v, tolerance)
            .map_err(|error| {
                ConvexCellHealingError::InvalidResultTopology(format!(
                    "面 {face_id:?} 参数曲线: {error}"
                ))
            })?;
        faces.push(face_id);
        debug_assert_eq!(face_index + 1, faces.len());
    }
    for component in components {
        let shell = topology.add_shell(true);
        topology.shells[shell.0].faces = component.into_iter().map(|index| faces[index]).collect();
    }
    shell_assembly::assemble(&mut topology)?;
    topology
        .validate()
        .map_err(|error| ConvexCellHealingError::InvalidResultTopology(format!("{error:?}")))?;
    Ok(HealedConvexCellBrep {
        topology,
        face_sources: sewn.face_sources,
    })
}

fn split_fragments(
    fragments: Vec<ConvexPlanarLoop>,
    splitter: crate::ExactPlane,
    tolerance: f32,
) -> Result<Vec<ConvexPlanarLoop>, ConvexCellHealingError> {
    let mut result = Vec::new();
    for fragment in fragments {
        match split_convex_planar_loop(&fragment, splitter, tolerance)
            .map_err(ConvexCellHealingError::FaceSplit)?
        {
            PlanarSplitResult::Split {
                positive, negative, ..
            } => {
                result.push(positive);
                result.push(negative);
            }
            PlanarSplitResult::Positive(fragment)
            | PlanarSplitResult::Negative(fragment)
            | PlanarSplitResult::Coplanar(fragment) => result.push(fragment),
        }
    }
    Ok(result)
}

/// 判断从当前面沿外法向进入另一单元时，是否立即遇到三维材料。
fn has_material_across_face(
    cell: &ExactConvexSolid,
    point: XYZ<f32>,
    direction: XYZ<f32>,
    tolerance: f32,
) -> bool {
    let mut entered_boundary = false;
    for face in &cell.faces {
        let distance = face.boundary.plane.signed_distance(point);
        if distance > tolerance {
            return false;
        }
        if distance >= -tolerance {
            let directional = face.boundary.plane.normal.dot(direction);
            if directional >= -tolerance {
                return false;
            }
            entered_boundary = true;
        }
    }
    entered_boundary
}

fn connected_face_components(face_count: usize, edges: &[crate::ExactSewnEdge]) -> Vec<Vec<usize>> {
    let mut adjacency = vec![Vec::new(); face_count];
    for edge in edges {
        adjacency[edge.first_face].push(edge.second_face);
        adjacency[edge.second_face].push(edge.first_face);
    }
    let mut visited = vec![false; face_count];
    let mut result = Vec::new();
    for seed in 0..face_count {
        if visited[seed] {
            continue;
        }
        let mut component = Vec::new();
        let mut queue = VecDeque::from([seed]);
        visited[seed] = true;
        while let Some(face) = queue.pop_front() {
            component.push(face);
            for neighbor in &adjacency[face] {
                if !visited[*neighbor] {
                    visited[*neighbor] = true;
                    queue.push_back(*neighbor);
                }
            }
        }
        result.push(component);
    }
    result
}

fn polygon_center(vertices: &[XYZ<f32>]) -> XYZ<f32> {
    vertices
        .iter()
        .copied()
        .fold(XYZ::new(0.0, 0.0, 0.0), |sum, point| sum + point)
        / vertices.len() as f32
}

fn polygon_normal(
    indices: &[usize],
    vertices: &[XYZ<f32>],
) -> Result<XYZ<f32>, ConvexCellHealingError> {
    let origin = vertices[indices[0]];
    for index in 1..indices.len() - 1 {
        // 面积的四次方不能与无量纲机器epsilon比较；直接消费Geometry的认证原点法向。
        if let Some(normal) = rcmg_geometry::triangle_unit_normal_f32([
            origin,
            vertices[indices[index]],
            vertices[indices[index + 1]],
        ])
        .map_err(|error| {
            ConvexCellHealingError::InvalidResultTopology(format!("面法向: {error}"))
        })? {
            let narrow = XYZ::new(normal.x as f32, normal.y as f32, normal.z as f32);
            if [normal.x, normal.y, normal.z]
                .into_iter()
                .zip([narrow.x, narrow.y, narrow.z])
                .any(|(wide, value)| !value.is_finite() || (wide != 0. && value == 0.))
            {
                return Err(ConvexCellHealingError::InvalidResultTopology(
                    "面法向不能表示为当前f32平面".into(),
                ));
            }
            return Ok(narrow);
        }
    }
    Err(ConvexCellHealingError::InvalidResultTopology(
        "边界面严格共线，不能伪造Z法向".into(),
    ))
}
