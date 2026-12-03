//! B-Rep 共享拓扑和 AP242 产品表示装配。

use alloc::format;
use alloc::vec::Vec;

use crate::exchange::Ap242PmiPackage;
use rcmg_topo::{BRepTopology, EdgeOrientation, FaceOrientation};

use super::bindings::{StepEntityCatalog, StepPmiTargetBinding};
use super::geometry::{edge_curve, point, surface};
use super::pmi::{PmiWriteContext, write_package};
use super::writer::{StepWriter, bool_value, escape, refs, step_number};
use super::{StepExportError, StepExportOptions, StepLengthUnit, validate};

/// 把当前精确 B-Rep 导出为 AP242 STEP 文本。
pub fn export_step_brep(
    topology: &BRepTopology,
    options: &StepExportOptions,
) -> Result<alloc::string::String, StepExportError> {
    export(topology, options, None)
}

/// 把精确 B-Rep 与关联语义/呈现 PMI 写入同一个 AP242 产品表示。
pub fn export_step_brep_with_pmi(
    topology: &BRepTopology,
    options: &StepExportOptions,
    package: &Ap242PmiPackage,
    bindings: &[StepPmiTargetBinding],
) -> Result<alloc::string::String, StepExportError> {
    export(topology, options, Some((package, bindings)))
}

fn export(
    topology: &BRepTopology,
    options: &StepExportOptions,
    package: Option<(&Ap242PmiPackage, &[StepPmiTargetBinding])>,
) -> Result<alloc::string::String, StepExportError> {
    validate(topology, options)?;
    let mut writer = StepWriter::new();
    let unit = add_units(&mut writer, options);
    let context = writer.add(format!(
        "(GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{})) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{},#{},#{})) REPRESENTATION_CONTEXT('',''))",
        unit.3, unit.0, unit.1, unit.2,
    ));
    let entities = TopologyExporter::new(topology, &mut writer).export()?;
    let (product_shape, product_representation) =
        add_product(&mut writer, options, context, &entities.solids);
    if let Some((package, bindings)) = package {
        write_package(
            &mut writer,
            package,
            PmiWriteContext {
                bindings,
                entities: &entities,
                topology,
                options,
                product_shape,
                product_representation,
                representation_context: context,
                length_unit: unit.0,
                angle_unit: unit.1,
            },
        )?;
    }
    Ok(writer.finish(options))
}

struct TopologyExporter<'a, 'b> {
    topology: &'a BRepTopology,
    writer: &'b mut StepWriter,
    vertices: Vec<i32>,
    edges: Vec<i32>,
    loops: Vec<Option<i32>>,
    faces: Vec<Option<i32>>,
    shells: Vec<Option<i32>>,
}

impl<'a, 'b> TopologyExporter<'a, 'b> {
    fn new(topology: &'a BRepTopology, writer: &'b mut StepWriter) -> Self {
        Self {
            topology,
            writer,
            vertices: Vec::new(),
            edges: Vec::new(),
            loops: alloc::vec![None; topology.loops.len()],
            faces: alloc::vec![None; topology.faces.len()],
            shells: alloc::vec![None; topology.shells.len()],
        }
    }

    fn export(mut self) -> Result<StepEntityCatalog, StepExportError> {
        for (index, vertex) in self.topology.vertices.iter().enumerate() {
            let geometry = point(self.writer, vertex.point);
            self.vertices.push(
                self.writer
                    .add(format!("VERTEX_POINT('vertex_{index}',#{geometry})")),
            );
        }
        for (index, edge) in self.topology.edges.iter().enumerate() {
            let (geometry, same_sense) = edge_curve(self.writer, edge)?;
            let start = self.vertices[edge.start_vertex.0];
            let end = self.vertices[edge.end_vertex.0];
            self.edges.push(self.writer.add(format!(
                "EDGE_CURVE('edge_{index}',#{start},#{end},#{geometry},{})",
                bool_value(same_sense),
            )));
        }
        let mut solids = Vec::new();
        for (index, solid) in self.topology.solids.iter().enumerate() {
            let shell = self.shell(solid.outer_shell.0)?;
            solids.push(
                self.writer
                    .add(format!("MANIFOLD_SOLID_BREP('solid_{index}',#{shell})")),
            );
        }
        Ok(StepEntityCatalog {
            vertices: self.vertices,
            edges: self.edges,
            faces: self.faces,
            solids,
        })
    }

    fn shell(&mut self, index: usize) -> Result<i32, StepExportError> {
        if let Some(value) = self.shells.get(index).copied().flatten() {
            return Ok(value);
        }
        let shell = self
            .topology
            .shells
            .get(index)
            .ok_or_else(|| StepExportError::InvalidInput("实体引用无效壳".into()))?;
        if !shell.closed {
            return Err(StepExportError::UnsupportedGeometry("开放壳".into()));
        }
        let face_indices = shell.faces.iter().map(|face| face.0).collect::<Vec<_>>();
        let mut faces = Vec::with_capacity(face_indices.len());
        for face in face_indices {
            faces.push(self.face(face)?);
        }
        let value = self
            .writer
            .add(format!("CLOSED_SHELL('shell_{index}',{})", refs(&faces)));
        self.shells[index] = Some(value);
        Ok(value)
    }

    fn face(&mut self, index: usize) -> Result<i32, StepExportError> {
        if let Some(value) = self.faces.get(index).copied().flatten() {
            return Ok(value);
        }
        let face = self
            .topology
            .faces
            .get(index)
            .ok_or_else(|| StepExportError::InvalidInput("壳引用无效面".into()))?;
        let outer = self.bound(face.outer_loop.0, true)?;
        let inner_indices = face
            .inner_loops
            .iter()
            .map(|item| item.0)
            .collect::<Vec<_>>();
        let mut bounds = alloc::vec![outer];
        for loop_index in inner_indices {
            bounds.push(self.bound(loop_index, false)?);
        }
        let geometry = surface(self.writer, &face.surface)?;
        let value = self.writer.add(format!(
            "ADVANCED_FACE('face_{index}',{},#{geometry},{})",
            refs(&bounds),
            bool_value(face.orientation == FaceOrientation::Forward),
        ));
        self.faces[index] = Some(value);
        Ok(value)
    }

    fn bound(&mut self, index: usize, outer: bool) -> Result<i32, StepExportError> {
        let loop_entity = self.loop_entity(index)?;
        let kind = if outer {
            "FACE_OUTER_BOUND"
        } else {
            "FACE_BOUND"
        };
        Ok(self.writer.add(format!("{kind}('',#{loop_entity},.T.)")))
    }

    fn loop_entity(&mut self, index: usize) -> Result<i32, StepExportError> {
        if let Some(value) = self.loops.get(index).copied().flatten() {
            return Ok(value);
        }
        let loop_item = self
            .topology
            .loops
            .get(index)
            .ok_or_else(|| StepExportError::InvalidInput("面引用无效环".into()))?;
        let occurrences = loop_item.edges.clone();
        let mut oriented = Vec::with_capacity(occurrences.len());
        for occurrence in occurrences {
            let edge = self.edges[occurrence.edge_id.0];
            let forward = occurrence.orientation == EdgeOrientation::Forward;
            oriented.push(self.writer.add(format!(
                "ORIENTED_EDGE('',*,*,#{edge},{})",
                bool_value(forward),
            )));
        }
        let value = self
            .writer
            .add(format!("EDGE_LOOP('',{})", refs(&oriented)));
        self.loops[index] = Some(value);
        Ok(value)
    }
}

fn add_units(writer: &mut StepWriter, options: &StepExportOptions) -> (i32, i32, i32, i32) {
    let length = add_length_unit(writer, options.length_unit);
    let angle = writer.add("(NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.))");
    let solid_angle = writer.add("(NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT())");
    let uncertainty = writer.add(format!(
        "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE({}),#{length},'distance_accuracy_value','')",
        step_number(options.uncertainty),
    ));
    (length, angle, solid_angle, uncertainty)
}

fn add_length_unit(writer: &mut StepWriter, unit: StepLengthUnit) -> i32 {
    match unit {
        StepLengthUnit::Millimeter => {
            writer.add("(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.))")
        }
        StepLengthUnit::Centimeter => {
            writer.add("(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.CENTI.,.METRE.))")
        }
        StepLengthUnit::Meter => writer.add("(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($,.METRE.))"),
        StepLengthUnit::Inch => add_conversion_unit(writer, "INCH", 0.0254),
        StepLengthUnit::Foot => add_conversion_unit(writer, "FOOT", 0.3048),
    }
}

fn add_conversion_unit(writer: &mut StepWriter, name: &str, metres: f32) -> i32 {
    let dimensions = writer.add("DIMENSIONAL_EXPONENTS(1.,0.,0.,0.,0.,0.,0.)");
    let metre = writer.add("(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($,.METRE.))");
    let factor = writer.add(format!(
        "LENGTH_MEASURE_WITH_UNIT(LENGTH_MEASURE({}),#{metre})",
        step_number(metres),
    ));
    writer.add(format!(
        "(CONVERSION_BASED_UNIT('{name}',#{factor}) LENGTH_UNIT() NAMED_UNIT(#{dimensions}))",
    ))
}

fn add_product(
    writer: &mut StepWriter,
    options: &StepExportOptions,
    context: i32,
    solids: &[i32],
) -> (i32, i32) {
    let application = writer.add("APPLICATION_CONTEXT('managed model based 3d engineering')");
    let product_context = writer.add(format!("PRODUCT_CONTEXT('',#{application},'mechanical')"));
    let product = writer.add(format!(
        "PRODUCT('{}','{}','',(#{}))",
        escape(&options.product_id),
        escape(&options.product_name),
        product_context
    ));
    let formation = writer.add(format!("PRODUCT_DEFINITION_FORMATION('','',#{product})"));
    let definition_context = writer.add(format!(
        "PRODUCT_DEFINITION_CONTEXT('part definition',#{application},'design')"
    ));
    let definition = writer.add(format!(
        "PRODUCT_DEFINITION('design','',#{formation},#{definition_context})"
    ));
    let shape = writer.add(format!("PRODUCT_DEFINITION_SHAPE('','',#{definition})"));
    let representation = writer.add(format!(
        "ADVANCED_BREP_SHAPE_REPRESENTATION('',{},#{context})",
        refs(solids)
    ));
    writer.add(format!(
        "SHAPE_DEFINITION_REPRESENTATION(#{shape},#{representation})"
    ));
    (shape, representation)
}
