use super::{
    BOMDelimitedFormat, BOMExportOptions, BOMOccurrence, BOMOccurrenceSet, BOMOptions,
    BOMPartSource, BOMPropertyRollup, BOMStructure, BillOfMaterials,
};
use crate::assembly::{ComponentId, PartId};
use alloc::{collections::BTreeMap, format, vec, vec::Vec};

fn occurrence(
    component: u64,
    part: u64,
    parent: &str,
    depth: usize,
    mass: Option<f32>,
) -> BOMOccurrence {
    BOMOccurrence {
        component_id: ComponentId::new(component),
        part_id: PartId::new(part),
        part_number: format!("P-{part}"),
        part_name: format!("零件 {part}"),
        description: None,
        material: Some("Steel".into()),
        unit_mass: mass,
        suppressed: false,
        reference: false,
        instance_path: format!("{parent}/component/{component}"),
        parent_path: parent.into(),
        depth,
        source: BOMPartSource::Internal,
        custom_properties: BTreeMap::new(),
    }
}

fn generate(occurrences: Vec<BOMOccurrence>, options: BOMOptions) -> BillOfMaterials {
    BillOfMaterials::generate_occurrences(
        BOMOccurrenceSet {
            occurrences,
            configuration: None,
            diagnostics: Vec::new(),
        },
        options,
    )
}

#[test]
fn flat_bom_merges_equal_parts_and_rolls_up_mass() {
    let report = generate(
        vec![
            occurrence(1, 10, "root/a", 2, Some(2.5)),
            occurrence(2, 10, "root/b", 2, Some(2.5)),
        ],
        BOMOptions {
            structure: BOMStructure::Flat,
            ..Default::default()
        },
    );
    assert_eq!(report.items.len(), 1);
    assert_eq!(report.items[0].quantity, 2);
    assert_eq!(report.items[0].unit_mass, Some(2.5));
    assert_eq!(report.items[0].mass, Some(5.0));
    assert_eq!(report.total_mass, Some(5.0));
}

#[test]
fn hierarchical_bom_keeps_parent_paths_separate() {
    let report = generate(
        vec![
            occurrence(1, 10, "root/a", 2, Some(1.0)),
            occurrence(2, 10, "root/b", 2, Some(1.0)),
        ],
        BOMOptions {
            structure: BOMStructure::Hierarchical,
            ..Default::default()
        },
    );
    assert_eq!(report.items.len(), 2);
    assert_eq!(report.items[0].parent_path.as_deref(), Some("root/a"));
    assert_eq!(report.items[1].parent_path.as_deref(), Some("root/b"));
}

#[test]
fn suppressed_and_reference_occurrences_follow_options() {
    let normal = occurrence(1, 10, "root", 1, Some(1.0));
    let mut suppressed = occurrence(2, 10, "root", 1, Some(1.0));
    suppressed.suppressed = true;
    let mut reference = occurrence(3, 10, "root", 1, Some(1.0));
    reference.reference = true;

    let default_report = generate(
        vec![normal.clone(), suppressed.clone(), reference.clone()],
        BOMOptions::default(),
    );
    assert_eq!(default_report.instance_count, 1);

    let complete_report = generate(
        vec![normal, suppressed, reference],
        BOMOptions {
            include_suppressed: true,
            include_reference: true,
            ..Default::default()
        },
    );
    assert_eq!(complete_report.instance_count, 3);
    assert_eq!(complete_report.items[0].suppressed_quantity, 1);
    assert_eq!(complete_report.items[0].reference_quantity, 1);
}

#[test]
fn top_level_and_incomplete_mass_have_explicit_semantics() {
    let mut missing_mass = occurrence(1, 10, "root", 1, None);
    missing_mass.material = None;
    let nested = occurrence(2, 20, "root/sub", 2, Some(3.0));
    let report = generate(
        vec![missing_mass, nested],
        BOMOptions {
            structure: BOMStructure::TopLevel,
            ..Default::default()
        },
    );
    assert_eq!(report.instance_count, 1);
    assert_eq!(report.items.len(), 1);
    assert_eq!(report.items[0].mass, None);
    assert_eq!(report.total_mass, None);
}

#[test]
fn custom_properties_report_uniform_mixed_and_missing_values() {
    let mut first = occurrence(1, 10, "root", 1, Some(1.0));
    first.custom_properties.insert("revision".into(), "A".into());
    first.custom_properties.insert("supplier".into(), "North".into());
    let mut second = occurrence(2, 10, "root", 1, Some(1.0));
    second.custom_properties.insert("revision".into(), "A".into());
    second.custom_properties.insert("supplier".into(), "South".into());
    second.custom_properties.insert("finish".into(), "Zinc".into());

    let report = generate(vec![first, second], BOMOptions::default());
    let properties = &report.items[0].custom_properties;
    assert_eq!(properties["revision"], BOMPropertyRollup::Uniform("A".into()));
    assert_eq!(properties["supplier"], BOMPropertyRollup::Mixed(vec!["North".into(), "South".into()]));
    assert_eq!(properties["finish"], BOMPropertyRollup::PartiallyMissing(vec!["Zinc".into()]));
}

#[test]
fn delimited_export_quotes_fields_and_emits_dynamic_columns() {
    let mut value = occurrence(1, 10, "root", 1, Some(1.0));
    value.part_name = "Bolt, \"M6\"".into();
    value.custom_properties.insert("supplier".into(), "A,B".into());
    let report = generate(vec![value], BOMOptions::default());
    let text = report.to_delimited(BOMExportOptions {
        format: BOMDelimitedFormat::Csv,
        include_source: true,
        include_instance_paths: true,
        include_custom_properties: true,
    });
    assert!(text.starts_with("item_number,part_id,part_number"));
    assert!(text.contains("property.supplier"));
    assert!(text.contains("\"Bolt, \"\"M6\"\"\""));
    assert!(text.contains("\"A,B\""));
    assert!(text.ends_with("\r\n"));
}
