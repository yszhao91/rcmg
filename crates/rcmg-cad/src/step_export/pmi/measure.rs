//! PMI 稳定拓扑引用到受影响几何度量的只读目录。

use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
};

use rcmg_topo::{BRepTopology, FaceId};

use crate::exact_curve_length::{ExactCurveLengthOptions, measure_curve_length};
use crate::exact_face_area::{ExactFaceAreaOptions, measure_face_area};
use crate::exchange::{Ap242PmiPackage, Ap242ShapeAspectRole};

use super::super::{
    StepExportError,
    bindings::{StepPmiTargetBinding, StepTopologyElement},
};

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct PmiAffectedMeasure {
    pub(super) curve_length: f64,
    pub(super) area: f64,
}

#[derive(Debug, Default)]
pub(super) struct PmiAffectedMeasureCatalog {
    values: BTreeMap<alloc::string::String, PmiAffectedMeasure>,
}

impl PmiAffectedMeasureCatalog {
    pub(super) fn get(&self, id: &str) -> Option<PmiAffectedMeasure> {
        self.values.get(id).copied()
    }

    pub(super) fn has_area(&self) -> bool {
        self.values.values().any(|value| value.area > 0.0)
    }
}

pub(super) fn build(
    package: &Ap242PmiPackage,
    bindings: &[StepPmiTargetBinding],
    topology: &BRepTopology,
) -> Result<PmiAffectedMeasureCatalog, StepExportError> {
    let mut values = BTreeMap::new();
    for item in &package.items {
        let mut elements = BTreeSet::new();
        for target in &item.targets {
            if !is_measurable_role(target.role) {
                continue;
            }
            let binding = bindings
                .iter()
                .find(|binding| {
                    binding.source_id == target.source_id
                        && binding.persistent_name == target.persistent_name
                })
                .ok_or_else(|| {
                    StepExportError::InvalidInput(format!(
                        "PMI {} 的受影响几何没有拓扑绑定: {}/{}",
                        item.id, target.source_id, target.persistent_name,
                    ))
                })?;
            elements.insert(binding.element);
        }
        let mut measure = PmiAffectedMeasure::default();
        for element in elements {
            accumulate(&mut measure, topology, element).map_err(|message| {
                StepExportError::InvalidInput(format!(
                    "PMI {} 受影响几何测量失败: {message}",
                    item.id
                ))
            })?;
        }
        if measure.area > 0.0 || measure.curve_length > 0.0 {
            values.insert(item.id.clone(), measure);
        }
    }
    Ok(PmiAffectedMeasureCatalog { values })
}

fn accumulate(
    output: &mut PmiAffectedMeasure,
    topology: &BRepTopology,
    element: StepTopologyElement,
) -> Result<(), alloc::string::String> {
    match element {
        StepTopologyElement::Vertex(_) => {}
        StepTopologyElement::Edge(index) => {
            let edge = topology
                .edges
                .get(index)
                .ok_or_else(|| alloc::string::String::from("边索引越界"))?;
            output.curve_length += f64::from(
                measure_curve_length(
                    &edge.curve,
                    edge.parameter_range,
                    ExactCurveLengthOptions::default(),
                )
                .map_err(|error| error.to_string())?,
            );
        }
        StepTopologyElement::Face(index) => {
            output.area += measure_face(topology, index)?;
        }
        StepTopologyElement::Solid(index) => {
            let solid = topology
                .solids
                .get(index)
                .ok_or_else(|| alloc::string::String::from("实体索引越界"))?;
            let mut faces = BTreeSet::new();
            for shell_id in core::iter::once(&solid.outer_shell).chain(&solid.inner_shells) {
                let shell = topology
                    .shells
                    .get(shell_id.0)
                    .ok_or_else(|| alloc::string::String::from("壳索引越界"))?;
                faces.extend(shell.faces.iter().map(|face| face.0));
            }
            for face in faces {
                output.area += measure_face(topology, face)?;
            }
        }
    }
    Ok(())
}

fn measure_face(topology: &BRepTopology, index: usize) -> Result<f64, alloc::string::String> {
    measure_face_area(topology, FaceId(index), ExactFaceAreaOptions::default())
        .map_err(|error| error.to_string())
}

const fn is_measurable_role(role: Ap242ShapeAspectRole) -> bool {
    matches!(
        role,
        Ap242ShapeAspectRole::Vertex
            | Ap242ShapeAspectRole::Edge
            | Ap242ShapeAspectRole::Face
            | Ap242ShapeAspectRole::Solid
    )
}
