//! G10 精确与二维交换的真实编解码往返基线。

use rcmg_cad::exact_primitives::{
    ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions,
};
use rcmg_cad::exchange::{
    DxfReadOptions, DxfWriteOptions, EmbeddedLengthUnit, ExactExchangeFormat, ExactImportOptions,
    ExchangeFidelity, ExchangeRepresentationKind, PlanarEntityGeometry, PlanarExchangeDocument,
    PlanarExchangeEntity, read_dxf, write_dxf,
};
use rcmg_cad::iges_export::{IgesExportLengthUnit, IgesExportOptions, export_iges_brep};
use rcmg_cad::import_exact;
use rcmg_cad::step_export::{StepExportOptions, StepLengthUnit, export_step_brep};
use rcmg_core::XYZ;
use rcmg_topo::BRepTopology;

#[test]
fn step_roundtrip_preserves_unit_product_exact_topology_and_names() {
    let source = cuboid();
    let text = export_step_brep(
        &source,
        &StepExportOptions {
            file_name: "mounting-plate.step".to_string(),
            product_id: "plate-001".to_string(),
            product_name: "Mounting Plate".to_string(),
            length_unit: StepLengthUnit::Inch,
            uncertainty: 1.0e-7,
        },
    )
    .expect("STEP 精确导出必须成功");
    let imported = import_exact(
        &text,
        ExactImportOptions {
            format: Some(ExactExchangeFormat::Step),
            ..ExactImportOptions::default()
        },
    )
    .expect("STEP 精确导入必须成功");
    assert_eq!(
        imported
            .embedded_unit
            .as_ref()
            .map(|unit| unit.name.as_str()),
        Some("inch")
    );
    let meters = imported
        .embedded_unit
        .as_ref()
        .map(|unit| unit.meters_per_model_unit)
        .expect("STEP 必须返回长度换算");
    assert!((meters - 0.0254).abs() <= 1.0e-9);
    assert_eq!(
        imported.metadata.document_name.as_deref(),
        Some("Mounting Plate")
    );
    assert_eq!(
        imported.metadata.representation,
        ExchangeRepresentationKind::ExactBrep
    );
    assert_eq!(imported.stats.solids, source.solids.len());
    assert_eq!(imported.stats.faces, source.faces.len());
    assert!(
        imported
            .metadata
            .objects
            .values()
            .all(|object| object.fidelity == ExchangeFidelity::Exact)
    );
    assert!(
        imported
            .metadata
            .objects
            .values()
            .any(|object| object.name.as_deref().is_some_and(|name| !name.is_empty()))
    );
    imported.topology.validate().expect("STEP 往返拓扑必须有效");
}

#[test]
fn iges_roundtrip_preserves_unit_product_and_exact_topology() {
    let source = cuboid();
    let text = export_iges_brep(
        &source,
        &IgesExportOptions {
            file_name: "mounting-plate.iges".to_string(),
            product_id: "plate-001".to_string(),
            product_name: "Mounting Plate".to_string(),
            length_unit: IgesExportLengthUnit::Centimeter,
            minimum_resolution: 1.0e-7,
        },
    )
    .expect("IGES 精确导出必须成功");
    let imported = import_exact(
        &text,
        ExactImportOptions {
            format: Some(ExactExchangeFormat::Iges),
            ..ExactImportOptions::default()
        },
    )
    .expect("IGES 精确导入必须成功");
    assert_eq!(
        imported
            .embedded_unit
            .as_ref()
            .map(|unit| unit.name.as_str()),
        Some("centimeter")
    );
    assert_eq!(
        imported.metadata.document_name.as_deref(),
        Some("Mounting Plate")
    );
    assert_eq!(
        imported.metadata.representation,
        ExchangeRepresentationKind::ExactBrep
    );
    assert_eq!(imported.stats.solids, source.solids.len());
    assert_eq!(imported.stats.faces, source.faces.len());
    imported.topology.validate().expect("IGES 往返拓扑必须有效");
}

#[test]
fn dxf_roundtrip_preserves_units_layers_and_parametric_entities() {
    let source = PlanarExchangeDocument {
        embedded_unit: Some(EmbeddedLengthUnit {
            name: "millimeter".to_string(),
            meters_per_model_unit: 0.001,
        }),
        blocks: Vec::new(),
        entities: vec![
            PlanarExchangeEntity {
                source_id: "line-1".to_string(),
                layer: "CUT".to_string(),
                geometry: PlanarEntityGeometry::Line {
                    start: [0.0, 0.0],
                    end: [40.0, 0.0],
                },
            },
            PlanarExchangeEntity {
                source_id: "hole-1".to_string(),
                layer: "HOLES".to_string(),
                geometry: PlanarEntityGeometry::Circle {
                    center: [20.0, 10.0],
                    radius: 4.0,
                },
            },
        ],
        diagnostics: Vec::new(),
    };
    let text = write_dxf(&source, DxfWriteOptions::default()).expect("DXF 写出必须成功");
    let imported = read_dxf(&text, DxfReadOptions::default()).expect("DXF 读取必须成功");
    assert_eq!(imported.embedded_unit, source.embedded_unit);
    assert_eq!(imported.entities.len(), 2);
    assert_eq!(imported.entities[0].layer, "CUT");
    assert_eq!(imported.entities[0].geometry, source.entities[0].geometry);
    assert_eq!(imported.entities[1].layer, "HOLES");
    assert_eq!(imported.entities[1].geometry, source.entities[1].geometry);
}

fn cuboid() -> BRepTopology {
    let frame = ExactPrimitiveFrame::from_xy(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )
    .expect("正交标架必须有效");
    ExactPrimitiveFactory::cuboid(frame, [40.0, 20.0, 10.0], ExactPrimitiveOptions::default())
        .expect("交换长方体必须构造成功")
}
