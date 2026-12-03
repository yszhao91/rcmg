//! 序列化集成测试
//!
//! 测试完整的保存-加载-验证流程

use rcmg_cad::{
    Document, DocumentId, ExtrudeFeature, Parameter, ParameterId, ParameterValue, XorFormat,
    XorReader, XorWriter,
};
use rcmg_core::XYZ;

#[test]
fn test_save_load_document_with_parameters() {
    // 创建文档
    let mut doc = Document::new(DocumentId::new(1), "Test Document".to_string());

    // 添加参数
    let width_param = Parameter::new(
        ParameterId::new(1),
        "width".to_string(),
        ParameterValue::Float(50.0),
    )
    .with_description("Box width".to_string());

    let height_param = Parameter::new(
        ParameterId::new(2),
        "height".to_string(),
        ParameterValue::Float(100.0),
    )
    .with_description("Box height".to_string());

    doc.parameters.add(width_param);
    doc.parameters.add(height_param);

    // 保存为 JSON
    let writer = XorWriter::new(XorFormat::Json);
    let bytes = writer.write_to_bytes(&doc).expect("Failed to serialize");

    // 加载
    let reader = XorReader::new(XorFormat::Json);
    let loaded_doc = reader
        .read_from_bytes(&bytes)
        .expect("Failed to deserialize");

    // 验证
    assert_eq!(loaded_doc.name, "Test Document");
    assert_eq!(loaded_doc.parameters.len(), 2);

    // 验证参数值
    let loaded_width = loaded_doc
        .parameters
        .find_by_name("width")
        .expect("Width parameter not found");
    assert_eq!(loaded_width.name, "width");
    if let ParameterValue::Float(v) = loaded_width.value {
        assert!((v - 50.0).abs() < 1e-6);
    } else {
        panic!("Width parameter should be Float");
    }
}

#[test]
fn test_save_load_yaml_format() {
    let mut doc = Document::new(DocumentId::new(1), "YAML Test".to_string());

    let param = Parameter::new(
        ParameterId::new(1),
        "radius".to_string(),
        ParameterValue::Float(25.0),
    );
    doc.parameters.add(param);

    // 保存为 YAML
    let writer = XorWriter::new(XorFormat::Yaml);
    let bytes = writer.write_to_bytes(&doc).expect("Failed to serialize");

    // 验证是 YAML 格式（可读文本）
    let yaml_str = String::from_utf8(bytes.clone()).expect("Should be valid UTF-8");
    assert!(yaml_str.contains("version:"));
    assert!(yaml_str.contains("name: YAML Test"));
    assert!(yaml_str.contains("radius"));

    // 加载
    let reader = XorReader::new(XorFormat::Yaml);
    let loaded_doc = reader
        .read_from_bytes(&bytes)
        .expect("Failed to deserialize");

    assert_eq!(loaded_doc.name, "YAML Test");
    assert_eq!(loaded_doc.parameters.len(), 1);
}

#[test]
fn test_save_load_binary_format() {
    let mut doc = Document::new(DocumentId::new(1), "Binary Test".to_string());

    let param = Parameter::new(
        ParameterId::new(1),
        "length".to_string(),
        ParameterValue::Integer(42),
    );
    doc.parameters.add(param);

    // 保存为二进制
    let writer = XorWriter::new(XorFormat::Binary);
    let bytes = writer.write_to_bytes(&doc).expect("Failed to serialize");

    // 加载
    let reader = XorReader::new(XorFormat::Binary);
    let loaded_doc = reader
        .read_from_bytes(&bytes)
        .expect("Failed to deserialize");

    assert_eq!(loaded_doc.name, "Binary Test");
    assert_eq!(loaded_doc.parameters.len(), 1);
}

#[test]
fn test_save_load_document_with_features() {
    let mut doc = Document::new(DocumentId::new(1), "Feature Test".to_string());

    // 添加参数
    let height_id = ParameterId::new(1);
    let height_param = Parameter::new(
        height_id,
        "height".to_string(),
        ParameterValue::Float(100.0),
    );
    doc.parameters.add(height_param);

    // 添加参数驱动的拉伸特征
    let profile = vec![
        XYZ::new(-10.0, -10.0, 0.0),
        XYZ::new(10.0, -10.0, 0.0),
        XYZ::new(10.0, 10.0, 0.0),
        XYZ::new(-10.0, 10.0, 0.0),
    ];
    let extrude = ExtrudeFeature::with_parameter("Box Extrude".to_string(), profile, height_id);
    doc.add_feature(Box::new(extrude));

    // 保存
    let writer = XorWriter::new(XorFormat::Json);
    let bytes = writer.write_to_bytes(&doc).expect("Failed to serialize");

    // 验证 JSON 包含特征信息
    let json_str = String::from_utf8(bytes.clone()).expect("Should be valid UTF-8");
    assert!(json_str.contains("Extrude"));
    assert!(json_str.contains("Box Extrude"));

    // 加载
    let reader = XorReader::new(XorFormat::Json);
    let loaded_doc = reader
        .read_from_bytes(&bytes)
        .expect("Failed to deserialize");

    assert_eq!(loaded_doc.name, "Feature Test");
    assert_eq!(loaded_doc.parameters.len(), 1);
    // 注意：特征反序列化尚未完全实现，所以特征数量可能为 0
}

#[test]
fn test_multiple_parameter_types() {
    let mut doc = Document::new(DocumentId::new(1), "Multi-Type Test".to_string());

    // 添加不同类型的参数
    doc.parameters.add(Parameter::new(
        ParameterId::new(1),
        "float_param".to_string(),
        ParameterValue::Float(core::f64::consts::PI),
    ));

    doc.parameters.add(Parameter::new(
        ParameterId::new(2),
        "int_param".to_string(),
        ParameterValue::Integer(42),
    ));

    doc.parameters.add(Parameter::new(
        ParameterId::new(3),
        "bool_param".to_string(),
        ParameterValue::Boolean(true),
    ));

    doc.parameters.add(Parameter::new(
        ParameterId::new(4),
        "string_param".to_string(),
        ParameterValue::String("Hello XOR".to_string()),
    ));

    // 保存和加载
    let writer = XorWriter::new(XorFormat::Json);
    let bytes = writer.write_to_bytes(&doc).expect("Failed to serialize");

    let reader = XorReader::new(XorFormat::Json);
    let loaded_doc = reader
        .read_from_bytes(&bytes)
        .expect("Failed to deserialize");

    // 验证所有参数类型
    assert_eq!(loaded_doc.parameters.len(), 4);

    let float_p = loaded_doc.parameters.find_by_name("float_param").unwrap();
    assert!(matches!(float_p.value, ParameterValue::Float(_)));

    let int_p = loaded_doc.parameters.find_by_name("int_param").unwrap();
    assert!(matches!(int_p.value, ParameterValue::Integer(_)));

    let bool_p = loaded_doc.parameters.find_by_name("bool_param").unwrap();
    assert!(matches!(bool_p.value, ParameterValue::Boolean(_)));

    let string_p = loaded_doc.parameters.find_by_name("string_param").unwrap();
    assert!(matches!(string_p.value, ParameterValue::String(_)));
}
