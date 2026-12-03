use rcmg_cad::api::exchange::mesh::{
    ExchangeMaterial, ExchangeMesh, ExchangeMeshAttributes, ExchangeSubmesh, MeshAttributeLoss,
    MeshExchangeMetadata, MeshExchangeOptions, MeshFormat, MeshLengthUnit, ObjFile, StlFile,
    StlTriangle, decode_mesh, discover_mesh_attachments, encode_mesh, exchange_mesh_from_brep,
};
use rcmg_cad::api::modeling::primitives::{
    ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions,
};
use rcmg_core::{XY, XYZ};
use rcmg_topo::TessellationOptions;

fn attributed_mesh() -> ExchangeMesh {
    ExchangeMesh {
        name: "housing".into(),
        positions: vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        ],
        attributes: ExchangeMeshAttributes {
            normals: Some(vec![XYZ::new(0.0, 0.0, 1.0); 4]),
            tex_coords: Some(vec![
                XY::new(0.0, 0.0),
                XY::new(1.0, 0.0),
                XY::new(1.0, 1.0),
                XY::new(0.0, 1.0),
            ]),
            colors: Some(vec![[0.25, 0.5, 0.75, 1.0]; 4]),
        },
        indices: vec![0, 1, 2, 0, 2, 3],
        submeshes: vec![
            ExchangeSubmesh {
                name: "front".into(),
                index_start: 0,
                index_count: 3,
                material: Some(0),
            },
            ExchangeSubmesh {
                name: "back".into(),
                index_start: 3,
                index_count: 3,
                material: Some(1),
            },
        ],
        materials: vec![
            ExchangeMaterial {
                name: "steel".into(),
                base_color: [0.7, 0.7, 0.75, 1.0],
                diffuse_texture: Some("steel.png".into()),
            },
            ExchangeMaterial {
                name: "paint".into(),
                base_color: [0.8, 0.1, 0.05, 0.9],
                diffuse_texture: None,
            },
        ],
        metadata: MeshExchangeMetadata {
            unit: MeshLengthUnit::Millimeter,
            max_geometric_error: Some(0.01),
            ..Default::default()
        },
    }
}

#[test]
fn obj_package_roundtrip_preserves_dense_attributes_materials_and_submeshes() {
    let source = attributed_mesh();
    let payload = encode_mesh(&source, MeshFormat::Obj).unwrap();
    assert_eq!(payload.attachments.len(), 1);
    assert_eq!(
        discover_mesh_attachments(&payload.bytes, MeshFormat::Obj).unwrap(),
        vec![payload.attachments[0].name.clone()]
    );
    assert!(payload.metadata.losses.contains(&MeshAttributeLoss::Unit));
    let decoded = decode_mesh(
        &payload.bytes,
        &payload.attachments,
        MeshFormat::Obj,
        MeshExchangeOptions {
            assumed_unit: MeshLengthUnit::Millimeter,
            max_geometric_error: Some(0.01),
        },
    )
    .unwrap();
    assert_eq!(decoded.triangle_count(), 2);
    assert_eq!(decoded.attributes.normals.as_ref().unwrap().len(), 4);
    assert_eq!(decoded.attributes.tex_coords.as_ref().unwrap().len(), 4);
    assert_eq!(decoded.attributes.colors.as_ref().unwrap().len(), 4);
    assert_eq!(
        decoded
            .submeshes
            .iter()
            .map(|item| item.name.as_str())
            .collect::<Vec<_>>(),
        vec!["front", "back"]
    );
    assert_eq!(decoded.materials, source.materials);
    assert_eq!(decoded.metadata.unit, MeshLengthUnit::Millimeter);
    assert_eq!(decoded.metadata.max_geometric_error, Some(0.01));
}

#[test]
fn stl_ascii_and_binary_share_one_loss_aware_contract() {
    let source = attributed_mesh();
    for format in [MeshFormat::StlAscii, MeshFormat::StlBinary] {
        let payload = encode_mesh(&source, format).unwrap();
        for loss in [
            MeshAttributeLoss::TexCoords,
            MeshAttributeLoss::Colors,
            MeshAttributeLoss::Materials,
            MeshAttributeLoss::Submeshes,
        ] {
            assert!(payload.metadata.losses.contains(&loss));
        }
        let decoded = decode_mesh(
            &payload.bytes,
            &[],
            format,
            MeshExchangeOptions {
                assumed_unit: MeshLengthUnit::Millimeter,
                max_geometric_error: Some(0.01),
            },
        )
        .unwrap();
        assert_eq!(decoded.triangle_count(), 2);
        assert_eq!(decoded.positions.len(), 6);
        assert_eq!(decoded.metadata.unit, MeshLengthUnit::Millimeter);
        assert_eq!(decoded.metadata.max_geometric_error, Some(0.01));
    }
}

#[test]
fn compatibility_obj_and_stl_apis_delegate_to_unified_codecs() {
    let obj = ObjFile::parse("v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3 4\n").unwrap();
    assert_eq!(obj.faces()[0].vertices, vec![0, 1, 2, 3]);

    let triangle = StlTriangle::new(
        XYZ::new(0.0, 0.0, 1.0),
        [
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        ],
    );
    let mut stl = StlFile::new("fixture".into());
    stl.add_triangle(triangle);
    let decoded = StlFile::from_binary(&stl.to_binary()).unwrap();
    assert_eq!(decoded.triangle_count(), 1);
    assert!((decoded.total_area() - 0.5).abs() < 1.0e-6);
}

#[test]
fn invalid_mesh_and_truncated_binary_are_rejected() {
    let mut invalid = attributed_mesh();
    invalid.indices.push(99);
    assert!(encode_mesh(&invalid, MeshFormat::Obj).is_err());
    assert!(decode_mesh(&[0; 83], &[], MeshFormat::StlBinary, Default::default()).is_err());
}

#[test]
fn exact_brep_reenters_the_unified_mesh_contract_after_obj_encoding() {
    let frame = ExactPrimitiveFrame::from_xy(
        XYZ::new(10.0, 20.0, 30.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )
    .unwrap();
    let brep =
        ExactPrimitiveFactory::cuboid(frame, [40.0, 20.0, 10.0], ExactPrimitiveOptions::default())
            .unwrap();
    let source = exchange_mesh_from_brep(
        &brep,
        TessellationOptions {
            chord_tolerance: 0.01,
            max_curve_depth: 12,
        },
        "fixture-block",
        MeshLengthUnit::Millimeter,
    )
    .unwrap();
    assert_eq!(source.submeshes.len(), 6);
    assert_eq!(source.metadata.max_geometric_error, Some(0.01));

    let payload = encode_mesh(&source, MeshFormat::Obj).unwrap();
    let imported = decode_mesh(
        &payload.bytes,
        &payload.attachments,
        MeshFormat::Obj,
        MeshExchangeOptions {
            assumed_unit: MeshLengthUnit::Millimeter,
            max_geometric_error: Some(0.01),
        },
    )
    .unwrap();

    assert_eq!(imported.triangle_count(), source.triangle_count());
    assert_eq!(imported.submeshes.len(), 6);
    assert_eq!(bounds(&imported.positions), bounds(&source.positions));
    assert_eq!(imported.metadata.unit, MeshLengthUnit::Millimeter);
    assert_eq!(imported.metadata.max_geometric_error, Some(0.01));
}

fn bounds(points: &[XYZ<f32>]) -> ([f32; 3], [f32; 3]) {
    let first = points[0];
    points.iter().skip(1).fold(
        ([first.x, first.y, first.z], [first.x, first.y, first.z]),
        |(mut min, mut max), point| {
            min[0] = min[0].min(point.x);
            min[1] = min[1].min(point.y);
            min[2] = min[2].min(point.z);
            max[0] = max[0].max(point.x);
            max[1] = max[1].max(point.y);
            max[2] = max[2].max(point.z);
            (min, max)
        },
    )
}
