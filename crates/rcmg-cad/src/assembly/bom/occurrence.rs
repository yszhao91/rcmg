//! 与装配文档实现无关的 BOM occurrence 聚合器。

use super::model::{
    BOMItem, BOMOccurrence, BOMOccurrenceSet, BOMOptions, BOMPropertyRollup, BOMStructure,
    BillOfMaterials,
};
use crate::assembly::{ComponentId, PartId};
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

struct WorkingItem {
    part_id: PartId,
    part_number: String,
    part_name: String,
    description: Option<String>,
    material: Option<String>,
    source: super::model::BOMPartSource,
    component_ids: Vec<ComponentId>,
    instance_paths: Vec<String>,
    parent_path: Option<String>,
    total_mass: f32,
    first_mass: Option<f32>,
    mass_complete: bool,
    mass_uniform: bool,
    suppressed_quantity: usize,
    reference_quantity: usize,
    custom_properties: BTreeMap<String, PropertyAggregate>,
}

struct PropertyAggregate {
    values: BTreeSet<String>,
    present_count: usize,
}

impl BillOfMaterials {
    /// 从已经递归物化的 occurrence 流生成 BOM。
    ///
    /// 该入口供不同装配文档模型共享，过滤、合并、编号和质量完整性规则只有一份。
    pub fn generate_occurrences(input: BOMOccurrenceSet, options: BOMOptions) -> Self {
        let configuration = input.configuration.or(options.configuration);
        let mut groups = BTreeMap::<(u64, String, String, String), WorkingItem>::new();
        for occurrence in input.occurrences {
            if should_skip(&occurrence, options) {
                continue;
            }
            let parent_path = matches!(
                options.structure,
                BOMStructure::Hierarchical | BOMStructure::TopLevel
            )
            .then(|| occurrence.parent_path.clone());
            let key = (
                occurrence.part_id.raw(),
                occurrence.part_number.clone(),
                occurrence.material.clone().unwrap_or_default(),
                parent_path.clone().unwrap_or_default(),
            );
            let item = groups.entry(key).or_insert_with(|| WorkingItem {
                part_id: occurrence.part_id,
                part_number: occurrence.part_number.clone(),
                part_name: occurrence.part_name.clone(),
                description: occurrence.description.clone(),
                material: occurrence.material.clone(),
                source: occurrence.source.clone(),
                component_ids: Vec::new(),
                instance_paths: Vec::new(),
                parent_path,
                total_mass: 0.0,
                first_mass: occurrence.unit_mass,
                mass_complete: true,
                mass_uniform: true,
                suppressed_quantity: 0,
                reference_quantity: 0,
                custom_properties: BTreeMap::new(),
            });
            accumulate_properties(item, &occurrence.custom_properties);
            item.component_ids.push(occurrence.component_id);
            item.instance_paths.push(occurrence.instance_path);
            item.suppressed_quantity += usize::from(occurrence.suppressed);
            item.reference_quantity += usize::from(occurrence.reference);
            accumulate_mass(item, occurrence.unit_mass);
        }

        let instance_count = groups.values().map(|item| item.component_ids.len()).sum();
        let mut total_mass = 0.0;
        let mut mass_complete = true;
        let items = groups
            .into_values()
            .enumerate()
            .map(|(index, item)| {
                let mass = item.mass_complete.then_some(item.total_mass);
                if let Some(value) = mass {
                    total_mass += value;
                } else {
                    mass_complete = false;
                }
                let quantity = item.component_ids.len();
                BOMItem {
                    item_number: (index + 1).to_string(),
                    part_id: item.part_id,
                    part_number: item.part_number,
                    part_name: item.part_name,
                    description: item.description,
                    quantity,
                    material: item.material,
                    unit_mass: (item.mass_complete && item.mass_uniform)
                        .then_some(item.first_mass)
                        .flatten(),
                    mass,
                    suppressed_quantity: item.suppressed_quantity,
                    reference_quantity: item.reference_quantity,
                    component_ids: item.component_ids,
                    instance_paths: item.instance_paths,
                    parent_path: item.parent_path,
                    source: item.source,
                    custom_properties: rollup_properties(item.custom_properties, quantity),
                }
            })
            .collect();
        Self {
            items,
            structure: options.structure,
            configuration,
            instance_count,
            total_mass: mass_complete.then_some(total_mass),
            diagnostics: input.diagnostics,
        }
    }
}

fn should_skip(occurrence: &BOMOccurrence, options: BOMOptions) -> bool {
    (occurrence.suppressed && !options.include_suppressed)
        || (occurrence.reference && !options.include_reference)
        || (options.structure == BOMStructure::TopLevel && occurrence.depth != 1)
}

fn accumulate_mass(item: &mut WorkingItem, mass: Option<f32>) {
    match mass {
        Some(value) if value.is_finite() && value >= 0.0 => {
            item.total_mass += value;
            item.mass_uniform &= item
                .first_mass
                .is_some_and(|first| (first - value).abs() <= 1.0e-6);
        }
        _ => item.mass_complete = false,
    }
}

fn accumulate_properties(
    item: &mut WorkingItem,
    properties: &BTreeMap<String, String>,
) {
    for (name, value) in properties {
        let aggregate = item
            .custom_properties
            .entry(name.clone())
            .or_insert_with(|| PropertyAggregate {
                values: BTreeSet::new(),
                present_count: 0,
            });
        aggregate.values.insert(value.clone());
        aggregate.present_count += 1;
    }
}

fn rollup_properties(
    properties: BTreeMap<String, PropertyAggregate>,
    quantity: usize,
) -> BTreeMap<String, BOMPropertyRollup> {
    properties
        .into_iter()
        .map(|(name, aggregate)| {
            let mut values = aggregate.values.into_iter().collect::<Vec<_>>();
            let rollup = if aggregate.present_count < quantity {
                BOMPropertyRollup::PartiallyMissing(values)
            } else if values.len() == 1 {
                BOMPropertyRollup::Uniform(values.remove(0))
            } else {
                BOMPropertyRollup::Mixed(values)
            };
            (name, rollup)
        })
        .collect()
}
