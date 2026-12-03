//! STEP 拓扑实体到当前精确 B-Rep 的身份保持适配器。

mod geometry;
mod topology;

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use rcmg_core::{RcmgError, Result, XYZ};
use rcmg_topo::{BRepTopology, EdgeId, FaceId, ShellId, VertexId};

use crate::step::{StepEntity, StepFile};

/// STEP 精确拓扑及原始实体编号到拓扑 ID 的来源映射。
#[derive(Debug, Clone)]
pub struct StepBrepImport {
    /// 当前 RCMG 权威精确拓扑。
    pub topology: BRepTopology,
    /// 用于稳定命名和重导入追踪的来源映射。
    pub provenance: StepBrepProvenance,
}

/// STEP 实体编号到对应拓扑元素的确定性映射。
#[derive(Debug, Clone, Default)]
pub struct StepBrepProvenance {
    /// `VERTEX_POINT` 实体编号到顶点 ID。
    pub vertices: BTreeMap<i32, VertexId>,
    /// `EDGE_CURVE` 实体编号到边 ID。
    pub edges: BTreeMap<i32, EdgeId>,
    /// `ADVANCED_FACE` 实体编号到面 ID。
    pub faces: BTreeMap<i32, FaceId>,
    /// `CLOSED_SHELL` 实体编号到壳 ID。
    pub shells: BTreeMap<i32, ShellId>,
    /// `MANIFOLD_SOLID_BREP` 实体编号到实体索引。
    pub solids: BTreeMap<i32, usize>,
}

pub(crate) struct AxisFrame {
    pub origin: XYZ<f32>,
    pub axis: XYZ<f32>,
    pub reference: XYZ<f32>,
    pub second: XYZ<f32>,
}

pub(crate) fn axis_frame(file: &StepFile, placement_id: i32) -> Result<AxisFrame> {
    let Some(StepEntity::Axis2Placement3D {
        location, axis, ref_direction, ..
    }) = file.get_entity(placement_id) else {
        return Err(RcmgError::InvalidReference);
    };
    let origin = file.get_point(*location)?;
    let axis = unit(axis.map_or(Ok(XYZ::new(0.0, 0.0, 1.0)), |id| file.get_direction(id))?)?;
    let hint = ref_direction.map_or(Ok(XYZ::new(1.0, 0.0, 0.0)), |id| file.get_direction(id))?;
    let projected = hint - axis * hint.dot(axis);
    let reference = unit(projected).unwrap_or_else(|_| stable_perpendicular(axis));
    let second = unit(axis.cross(reference))?;
    Ok(AxisFrame { origin, axis, reference, second })
}

pub(crate) fn parse_step_brep(file: &StepFile) -> Result<BRepTopology> {
    parse_step_brep_with_provenance(file).map(|result| result.topology)
}

pub(crate) fn parse_step_brep_with_provenance(file: &StepFile) -> Result<StepBrepImport> {
    StepBrepBuilder::new(file).build()
}

pub(super) struct StepBrepBuilder<'a> {
    pub(super) file: &'a StepFile,
    pub(super) topology: BRepTopology,
    pub(super) vertices: BTreeMap<i32, VertexId>,
    pub(super) edges: BTreeMap<i32, EdgeId>,
    pub(super) faces: BTreeMap<i32, FaceId>,
    pub(super) shells: BTreeMap<i32, ShellId>,
    pub(super) solids: BTreeMap<i32, usize>,
}

impl<'a> StepBrepBuilder<'a> {
    fn new(file: &'a StepFile) -> Self {
        Self {
            file,
            topology: BRepTopology::new(),
            vertices: BTreeMap::new(),
            edges: BTreeMap::new(),
            faces: BTreeMap::new(),
            shells: BTreeMap::new(),
            solids: BTreeMap::new(),
        }
    }

    fn build(mut self) -> Result<StepBrepImport> {
        let solids = self.file.entities().iter().filter_map(|(reference, entity)| {
            let StepEntity::ManifoldSolidBrep { outer, .. } = entity else { return None };
            Some((*reference, *outer))
        }).collect::<Vec<_>>();
        if solids.is_empty() {
            return Err(parse_error("STEP 文件不包含 MANIFOLD_SOLID_BREP"));
        }
        for (solid_reference, shell_reference) in solids {
            let shell = self.shell(shell_reference)?;
            let solid_index = self.topology.solids.len();
            self.topology.add_solid(shell);
            self.solids.insert(solid_reference, solid_index);
        }
        Ok(StepBrepImport {
            topology: self.topology,
            provenance: StepBrepProvenance {
                vertices: self.vertices,
                edges: self.edges,
                faces: self.faces,
                shells: self.shells,
                solids: self.solids,
            },
        })
    }
}

pub(super) fn parse_error(message: impl Into<String>) -> RcmgError {
    RcmgError::ParseError(message.into())
}

pub(crate) fn expand_step_knots(knots: &[f32], multiplicities: &[i32]) -> Result<Vec<f32>> {
    if knots.len() != multiplicities.len() || knots.is_empty()
        || knots.iter().any(|value| !value.is_finite())
        || knots.windows(2).any(|pair| pair[0] > pair[1])
        || multiplicities.iter().any(|value| *value <= 0)
    {
        return Err(parse_error("STEP B 样条节点或重数无效"));
    }
    let mut expanded = Vec::new();
    for (knot, multiplicity) in knots.iter().zip(multiplicities) {
        expanded.extend(core::iter::repeat_n(*knot, *multiplicity as usize));
    }
    Ok(expanded)
}

fn stable_perpendicular(axis: XYZ<f32>) -> XYZ<f32> {
    let seed = if axis.x.abs() < 0.8 { XYZ::new(1.0, 0.0, 0.0) }
        else { XYZ::new(0.0, 1.0, 0.0) };
    unit(seed - axis * seed.dot(axis)).unwrap_or(XYZ::new(0.0, 0.0, 1.0))
}

fn unit(value: XYZ<f32>) -> Result<XYZ<f32>> {
    let length = value.length();
    if !length.is_finite() || length <= 1.0e-12 {
        return Err(parse_error("STEP 轴放置包含退化方向"));
    }
    Ok(value / length)
}
