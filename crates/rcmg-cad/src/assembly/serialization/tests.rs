use super::*;
    use crate::assembly::{Assembly, PartFormat, PartReference};

    #[test]
    fn test_hex_encode_decode() {
        let data = vec![0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef];
        let encoded = hex_encode(&data);
        assert_eq!(encoded, "0123456789abcdef");

        let decoded = hex_decode(&encoded).unwrap();
        assert_eq!(decoded, data);
    }

    #[test]
    fn test_hex_decode_invalid_length() {
        let result = hex_decode("abc");
        assert!(result.is_err());
    }

    #[test]
    fn test_hex_decode_invalid_chars() {
        let result = hex_decode("ghij");
        assert!(result.is_err());
    }

    #[test]
    fn test_part_format_conversion() {
        assert_eq!(
            AssemblySerializer::part_format_to_string(PartFormat::STEP),
            "STEP"
        );
        assert_eq!(
            AssemblySerializer::part_format_to_string(PartFormat::IGES),
            "IGES"
        );
        assert_eq!(
            AssemblySerializer::part_format_to_string(PartFormat::STL),
            "STL"
        );
        assert_eq!(
            AssemblySerializer::part_format_to_string(PartFormat::OBJ),
            "OBJ"
        );

        assert_eq!(
            AssemblySerializer::part_format_from_string("STEP").unwrap(),
            PartFormat::STEP
        );
        assert_eq!(
            AssemblySerializer::part_format_from_string("IGES").unwrap(),
            PartFormat::IGES
        );
        assert_eq!(
            AssemblySerializer::part_format_from_string("STL").unwrap(),
            PartFormat::STL
        );
        assert_eq!(
            AssemblySerializer::part_format_from_string("OBJ").unwrap(),
            PartFormat::OBJ
        );
        assert_eq!(
            AssemblySerializer::part_format_from_string("Unknown").unwrap(),
            PartFormat::Unknown
        );
    }

    #[test]
    fn test_alignment_conversion() {
        assert_eq!(
            AssemblySerializer::alignment_to_string(Alignment::Aligned),
            "Aligned"
        );
        assert_eq!(
            AssemblySerializer::alignment_to_string(Alignment::AntiAligned),
            "AntiAligned"
        );

        assert_eq!(
            AssemblySerializer::alignment_from_string("Aligned").unwrap(),
            Alignment::Aligned
        );
        assert_eq!(
            AssemblySerializer::alignment_from_string("AntiAligned").unwrap(),
            Alignment::AntiAligned
        );
        assert!(AssemblySerializer::alignment_from_string("Invalid").is_err());
    }

    #[test]
    fn test_part_reference_external_conversion() {
        let part_ref = PartReference::External {
            path: "test.step".to_string(),
            format: PartFormat::STEP,
        };

        let schema = AssemblySerializer::part_reference_to_schema(&part_ref);
        let restored = AssemblySerializer::part_reference_from_schema(&schema).unwrap();

        match restored {
            PartReference::External { path, format } => {
                assert_eq!(path, "test.step");
                assert_eq!(format, PartFormat::STEP);
            }
            _ => panic!("Expected External variant"),
        }
    }

    #[test]
    fn test_part_reference_internal_conversion() {
        let data = vec![1, 2, 3, 4, 5];
        let part_ref = PartReference::Internal { data: data.clone() };

        let schema = AssemblySerializer::part_reference_to_schema(&part_ref);
        let restored = AssemblySerializer::part_reference_from_schema(&schema).unwrap();

        match restored {
            PartReference::Internal {
                data: restored_data,
            } => {
                assert_eq!(restored_data, data);
            }
            _ => panic!("Expected Internal variant"),
        }
    }

    #[test]
    fn test_part_reference_parametric_conversion() {
        let mut params = BTreeMap::new();
        params.insert("width".to_string(), 10.0);
        params.insert("height".to_string(), 20.0);

        let part_ref = PartReference::Parametric {
            generator: "box".to_string(),
            parameters: params.clone(),
        };

        let schema = AssemblySerializer::part_reference_to_schema(&part_ref);
        let restored = AssemblySerializer::part_reference_from_schema(&schema).unwrap();

        match restored {
            PartReference::Parametric {
                generator,
                parameters,
            } => {
                assert_eq!(generator, "box");
                assert_eq!(parameters, params);
            }
            _ => panic!("Expected Parametric variant"),
        }
    }

    #[test]
    fn test_empty_assembly_serialization() {
        let assembly = Assembly::new("测试装配体");
        let schema = to_schema(&assembly);

        assert_eq!(schema.metadata.name, "测试装配体");
        assert!(schema.part_library.is_empty());
        assert!(schema.components.is_empty());
        assert!(schema.mates.is_empty());
    }

    #[test]
    fn test_assembly_roundtrip() {
        let mut assembly = Assembly::new("测试装配体");

        // 添加零件到库
        let part_id = PartId::new(1);
        assembly.add_part_to_library(
            part_id,
            PartReference::External {
                path: "part1.step".to_string(),
                format: PartFormat::STEP,
            },
        );

        // 添加组件
        let _comp_id = assembly.add_component("组件1", part_id).unwrap();

        // 序列化
        let schema = to_schema(&assembly);

        // 反序列化
        let restored = from_schema(&schema).unwrap();

        // 验证
        assert_eq!(restored.name, "测试装配体");
        assert_eq!(restored.part_library_iter().count(), 1);
        assert_eq!(restored.components_iter().count(), 1);
    }

    #[test]
    fn test_assembly_with_metadata() {
        let mut assembly = Assembly::new("测试装配体");
        assembly.metadata.author = Some("测试作者".to_string());
        assembly.metadata.description = Some("测试描述".to_string());

        let schema = to_schema(&assembly);
        let restored = from_schema(&schema).unwrap();

        assert_eq!(restored.metadata.author, Some("测试作者".to_string()));
        assert_eq!(restored.metadata.description, Some("测试描述".to_string()));
    }
