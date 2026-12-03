//! 独立构造 DXF 组码字节，避免用同一个上游 writer 自证 reader。

use super::*;
use crate::exchange::{PlanarEntityGeometry, read_dxf};

fn text(bytes: &mut Vec<u8>, code: i16, value: &str) {
    bytes.extend(code.to_le_bytes());
    bytes.extend(value.as_bytes());
    bytes.push(0);
}

fn real(bytes: &mut Vec<u8>, code: i16, value: f64) {
    bytes.extend(code.to_le_bytes());
    bytes.extend(value.to_le_bytes());
}

fn line(x: f64) -> Vec<u8> {
    let mut bytes = b"AutoCAD Binary DXF\r\n\x1a\0".to_vec();
    text(&mut bytes, 0, "SECTION");
    text(&mut bytes, 2, "HEADER");
    text(&mut bytes, 9, "$ACADVER");
    text(&mut bytes, 1, "AC1032");
    text(&mut bytes, 9, "$INSUNITS");
    bytes.extend(70_i16.to_le_bytes());
    bytes.extend(4_i16.to_le_bytes());
    text(&mut bytes, 0, "ENDSEC");
    text(&mut bytes, 0, "SECTION");
    text(&mut bytes, 2, "ENTITIES");
    text(&mut bytes, 0, "LINE");
    text(&mut bytes, 5, "A1");
    text(&mut bytes, 8, "构件");
    for (code, value) in [(10, x), (20, -2.5), (11, 100.0), (21, 200.0)] {
        real(&mut bytes, code, value);
    }
    text(&mut bytes, 0, "ENDSEC");
    text(&mut bytes, 0, "EOF");
    bytes
}

#[test]
fn utf8_keeps_source_allocation_without_coercing_bad_numbers() {
    let source = "0\nSECTION\n2\nENTITIES\n0\nLINE\n10\ninvalid\n20\n0\n11\n1\n21\n1\n0\nENDSEC\n";
    let bytes = source.as_bytes().to_vec();
    let source_allocation = bytes.as_ptr();
    let normalized = normalize_dxf_source(bytes, DxfReadOptions::default()).unwrap();
    assert_eq!(normalized.as_ptr(), source_allocation);
    assert_eq!(normalized, source);
    assert_eq!(
        read_dxf(&normalized, DxfReadOptions::default())
            .unwrap_err()
            .code,
        "dxf.number_invalid"
    );
}

#[test]
fn binary_uses_original_entity_semantics_and_preserves_f64() {
    let x = 1.234_567_890_123_456_7;
    let bytes = line(x);
    let normalized = normalize_dxf_source(bytes, DxfReadOptions::default()).unwrap();
    let document = read_dxf(&normalized, DxfReadOptions::default()).unwrap();
    assert_eq!(document.embedded_unit.unwrap().meters_per_model_unit, 0.001);
    assert_eq!(document.entities.len(), 1);
    let entity = &document.entities[0];
    assert_eq!(entity.layer, "构件");
    assert!(normalized.contains("A1"));
    let PlanarEntityGeometry::Line { start, end } = entity.geometry else {
        panic!("应是原生线段")
    };
    assert_eq!(start[0].to_bits(), x.to_bits());
    assert_eq!(start[1], -2.5);
    assert_eq!(end, [100.0, 200.0]);
}

#[test]
fn binary_rejects_every_non_finite_number() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            normalize_dxf_source(line(value), DxfReadOptions::default())
                .unwrap_err()
                .code,
            "dxf.number_invalid"
        );
    }
}

#[test]
fn source_and_pair_limits_are_independent() {
    let bytes = line(1.0);
    for options in [
        DxfReadOptions {
            maximum_input_bytes: bytes.len() - 1,
            ..Default::default()
        },
        DxfReadOptions {
            maximum_group_pairs: 1,
            ..Default::default()
        },
    ] {
        assert_eq!(
            normalize_dxf_source(bytes.clone(), options)
                .unwrap_err()
                .code,
            "dxf.resource_limit"
        );
    }
}

#[test]
fn canonical_text_growth_is_charged_before_writing() {
    let mut bytes = b"AutoCAD Binary DXF\r\n\x1a\0".to_vec();
    for _ in 0..64 {
        real(&mut bytes, 10, 1.234_567_890_123_456_7e-200);
    }
    let options = DxfReadOptions {
        maximum_input_bytes: bytes.len(),
        ..Default::default()
    };
    assert_eq!(
        normalize_dxf_source(bytes, options).unwrap_err().code,
        "dxf.resource_limit"
    );
}

#[test]
fn truncated_binary_double_returns_structured_error() {
    let mut bytes = b"AutoCAD Binary DXF\r\n\x1a\0".to_vec();
    bytes.extend(10_i16.to_le_bytes());
    bytes.extend([0; 7]);
    assert_eq!(
        normalize_dxf_source(bytes, DxfReadOptions::default())
            .unwrap_err()
            .code,
        "dxf.binary_invalid"
    );
}

#[test]
fn strings_cannot_inject_group_codes() {
    for value in ["name\n0\nLINE", "name\r0", "\u{fffd}"] {
        let mut bytes = b"AutoCAD Binary DXF\r\n\x1a\0".to_vec();
        text(&mut bytes, 8, value);
        assert!(normalize_dxf_source(bytes, DxfReadOptions::default()).is_err());
    }
}

#[test]
fn invalid_utf8_is_not_lossily_decoded() {
    assert_eq!(
        normalize_dxf_source(b"0\n\xff\n".to_vec(), DxfReadOptions::default())
            .unwrap_err()
            .code,
        "dxf.source_encoding"
    );
}

#[test]
fn unknown_binary_code_page_cannot_silently_fall_back() {
    let mut bytes = b"AutoCAD Binary DXF\r\n\x1a\0".to_vec();
    text(&mut bytes, 9, "$DWGCODEPAGE");
    text(&mut bytes, 3, "UNKNOWN_CODE_PAGE");
    assert_eq!(
        normalize_dxf_source(bytes, DxfReadOptions::default())
            .unwrap_err()
            .code,
        "dxf.source_encoding"
    );
}
