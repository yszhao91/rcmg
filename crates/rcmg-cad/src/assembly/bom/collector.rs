//! BOM 装配树遍历、配置过滤与确定性合并。

use super::model::{
    BOMDiagnostic, BOMDiagnosticCode, BOMOccurrence, BOMOccurrenceSet, BOMOptions,
    BOMPartSource, BillOfMaterials,
};
use crate::assembly::{
    Assembly, AssemblyNode, ComponentId, ComponentInstance, ConfigurationId, PartId,
    PartReference,
};
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

impl BillOfMaterials {
    /// 从装配聚合根生成确定性 BOM。
    pub fn generate(assembly: &Assembly, options: BOMOptions) -> Self {
        Collector::new(assembly, options).collect()
    }
}

struct ComponentSnapshot {
    reference: bool,
    mass: Option<f32>,
    part_number: String,
    description: Option<String>,
    material: Option<String>,
    custom_properties: BTreeMap<String, String>,
}

struct Collector<'a> {
    assembly: &'a Assembly,
    options: BOMOptions,
    configuration_id: Option<ConfigurationId>,
    occurrences: Vec<BOMOccurrence>,
    seen: BTreeSet<ComponentId>,
    diagnostics: Vec<BOMDiagnostic>,
}

impl<'a> Collector<'a> {
    fn new(assembly: &'a Assembly, options: BOMOptions) -> Self {
        let requested = options.configuration.or(assembly.active_configuration());
        let configuration = requested.and_then(|id| {
            assembly
                .configurations_iter()
                .find_map(|(candidate, value)| (*candidate == id).then_some(value))
        });
        let mut diagnostics = Vec::new();
        if requested.is_some() && configuration.is_none() {
            diagnostics.push(BOMDiagnostic {
                code: BOMDiagnosticCode::MissingConfiguration,
                component_id: None,
                message: "BOM 请求的装配配置不存在".to_string(),
            });
        }
        Self {
            assembly,
            options,
            configuration_id: requested.filter(|_| configuration.is_some()),
            occurrences: Vec::new(),
            seen: BTreeSet::new(),
            diagnostics,
        }
    }

    fn collect(mut self) -> BillOfMaterials {
        let root_name = self.assembly.name.clone();
        self.visit(&self.assembly.tree.root, &root_name, 0);
        for (id, _) in self.assembly.components_iter() {
            if !self.seen.contains(id) {
                self.diagnostics.push(BOMDiagnostic {
                    code: BOMDiagnosticCode::OrphanComponent,
                    component_id: Some(*id),
                    message: format!("组件 {} 未出现在装配树中", id.raw()),
                });
            }
        }

        let input = BOMOccurrenceSet {
            occurrences: self.occurrences,
            configuration: self.configuration_id,
            diagnostics: self.diagnostics,
        };
        BillOfMaterials::generate_occurrences(input, self.options)
    }

    fn visit(&mut self, node: &AssemblyNode, parent: &str, depth: usize) {
        match node {
            AssemblyNode::Assembly { name, children, .. } => {
                let path = if depth == 0 {
                    parent.to_string()
                } else {
                    join_path(parent, name)
                };
                for child in children {
                    self.visit(child, &path, depth + 1);
                }
            }
            AssemblyNode::Component { id, part_id, name } => {
                self.push(*id, *part_id, name, parent, depth)
            }
        }
    }

    fn push(&mut self, id: ComponentId, part_id: PartId, name: &str, parent: &str, depth: usize) {
        self.seen.insert(id);
        let Some(snapshot) = self.component_snapshot(id, part_id) else {
            self.diagnostics.push(BOMDiagnostic {
                code: BOMDiagnosticCode::MissingComponent,
                component_id: Some(id),
                message: format!("装配树引用了缺失组件 {}", id.raw()),
            });
            return;
        };
        let suppressed = self.assembly.is_component_suppressed_for_configuration(
            id,
            self.configuration_id,
        );
        let source = self.part_source(part_id, id);
        self.occurrences.push(BOMOccurrence {
            component_id: id,
            part_id,
            part_number: snapshot.part_number,
            part_name: name.to_string(),
            description: snapshot.description,
            material: snapshot.material,
            unit_mass: snapshot.mass,
            suppressed,
            reference: snapshot.reference,
            instance_path: join_path(parent, name),
            parent_path: parent.to_string(),
            depth,
            source,
            custom_properties: snapshot.custom_properties,
        });
    }

    fn component_snapshot(&self, id: ComponentId, part_id: PartId) -> Option<ComponentSnapshot> {
        let component = self
            .assembly
            .components_iter()
            .find_map(|(candidate, value)| (*candidate == id).then_some(value))?;
        Some(ComponentSnapshot {
            reference: component.is_reference,
            mass: component.mass,
            part_number: property(component, "part_number")
                .unwrap_or_else(|| format!("P-{}", part_id.raw())),
            description: component.get_property("description").map(ToString::to_string),
            material: component.get_property("material").map(ToString::to_string),
            custom_properties: component
                .properties
                .iter()
                .filter(|(name, _)| !is_standard_property(name))
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect(),
        })
    }

    fn part_source(&mut self, part_id: PartId, component_id: ComponentId) -> BOMPartSource {
        match self
            .assembly
            .part_library_iter()
            .find_map(|(id, value)| (*id == part_id).then_some(value))
        {
            Some(PartReference::Catalog { catalog_id }) => BOMPartSource::Catalog {
                catalog_id: catalog_id.clone(),
            },
            Some(PartReference::External { path, format }) => {
                BOMPartSource::External { path: path.clone(), format: *format }
            }
            Some(PartReference::Internal { .. }) => BOMPartSource::Internal,
            Some(PartReference::Parametric { generator, .. }) => {
                BOMPartSource::Parametric { generator: generator.clone() }
            }
            None => {
                self.diagnostics.push(BOMDiagnostic {
                    code: BOMDiagnosticCode::MissingPartReference,
                    component_id: Some(component_id),
                    message: format!(
                        "组件 {} 的零件引用 {} 缺失",
                        component_id.raw(),
                        part_id.raw()
                    ),
                });
                BOMPartSource::Missing
            }
        }
    }
}

fn property(component: &ComponentInstance, name: &str) -> Option<String> {
    component
        .get_property(name)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

fn is_standard_property(name: &str) -> bool {
    matches!(name, "part_number" | "description" | "material" | "mass_kg")
}

fn join_path(parent: &str, name: &str) -> String {
    if parent.is_empty() {
        name.to_string()
    } else {
        format!("{parent}/{name}")
    }
}
