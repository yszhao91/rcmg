    use super::*;
    use alloc::collections::BTreeMap;
    use alloc::vec::Vec;
    use crate::assembly::{Assembly, ComponentId};
    use rcmg_core::XYZ;

    #[test]
    fn test_interference_checker_creation() {
        let checker = InterferenceChecker::new();
        assert_eq!(checker.tolerance(), 1e-6);

        let checker_custom = InterferenceChecker::with_tolerance(1e-3);
        assert_eq!(checker_custom.tolerance(), 1e-3);
    }

    #[test]
    fn test_clearance_analysis_creation() {
        let analysis = ClearanceAnalysis::new();
        // ClearanceAnalysis 没有公开 tolerance 字段，只测试创建成功
        let _ = analysis;

        let analysis_custom = ClearanceAnalysis::with_sample_density(200);
        let _ = analysis_custom;
    }

    #[test]
    fn test_interference_checker_empty_assembly() {
        let assembly = Assembly::new("空装配体");
        let checker = InterferenceChecker::new();
        let result = checker.check(&assembly).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_clearance_analysis_empty_assembly() {
        let assembly = Assembly::new("空装配体");
        let analysis = ClearanceAnalysis::new();
        let result = analysis.analyze(&assembly).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_load_mesh_from_data_invalid() {
        // 测试数据太短
        let data = vec![0u8; 4];
        let result = InterferenceChecker::load_mesh_from_data_static(&data);
        assert!(result.is_err());
    }

    #[test]
    fn test_load_mesh_from_data_valid() {
        // 构造有效的网格数据：2个顶点，1个三角形（索引重复以满足3个索引）
        let mut data = Vec::new();

        // 顶点数量：2
        data.extend_from_slice(&2u32.to_le_bytes());

        // 顶点1: (0.0, 0.0, 0.0)
        data.extend_from_slice(&0.0f32.to_le_bytes());
        data.extend_from_slice(&0.0f32.to_le_bytes());
        data.extend_from_slice(&0.0f32.to_le_bytes());

        // 顶点2: (1.0, 0.0, 0.0)
        data.extend_from_slice(&1.0f32.to_le_bytes());
        data.extend_from_slice(&0.0f32.to_le_bytes());
        data.extend_from_slice(&0.0f32.to_le_bytes());

        // 索引数量：3
        data.extend_from_slice(&3u32.to_le_bytes());

        // 索引：0, 1, 0
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&1u32.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());

        let result = InterferenceChecker::load_mesh_from_data_static(&data);
        assert!(result.is_ok());

        let (vertices, indices) = result.unwrap();
        assert_eq!(vertices.len(), 2);
        assert_eq!(indices.len(), 3);
        assert_eq!(vertices[0], XYZ::new(0.0, 0.0, 0.0));
        assert_eq!(vertices[1], XYZ::new(1.0, 0.0, 0.0));
    }

    #[test]
    fn test_generate_box_mesh() {
        let mut params = BTreeMap::new();
        params.insert("width".to_string(), 2.0);
        params.insert("height".to_string(), 3.0);
        params.insert("depth".to_string(), 4.0);

        let result = InterferenceChecker::generate_mesh_from_parameters_static("box", &params);
        assert!(result.is_ok());

        let (vertices, indices) = result.unwrap();
        assert_eq!(vertices.len(), 24); // 6个面 × 4个顶点
        assert_eq!(indices.len(), 36); // 6个面 × 2个三角形 × 3个索引
    }

    #[test]
    fn test_generate_sphere_mesh() {
        let mut params = BTreeMap::new();
        params.insert("radius".to_string(), 1.0);
        params.insert("segments".to_string(), 8.0);
        params.insert("rings".to_string(), 6.0);

        let result = InterferenceChecker::generate_mesh_from_parameters_static("sphere", &params);
        assert!(result.is_ok());

        let (vertices, indices) = result.unwrap();
        assert!(!vertices.is_empty());
        assert!(!indices.is_empty());
        assert_eq!(indices.len() % 3, 0); // 索引数量应该是3的倍数
    }

    #[test]
    fn test_generate_cylinder_mesh() {
        let mut params = BTreeMap::new();
        params.insert("radius".to_string(), 1.0);
        params.insert("height".to_string(), 2.0);
        params.insert("segments".to_string(), 16.0);

        let result = InterferenceChecker::generate_mesh_from_parameters_static("cylinder", &params);
        assert!(result.is_ok());

        let (vertices, indices) = result.unwrap();
        assert!(!vertices.is_empty());
        assert!(!indices.is_empty());
    }

    #[test]
    fn test_generate_cone_mesh() {
        let mut params = BTreeMap::new();
        params.insert("radius".to_string(), 1.0);
        params.insert("height".to_string(), 2.0);
        params.insert("segments".to_string(), 12.0);

        let result = InterferenceChecker::generate_mesh_from_parameters_static("cone", &params);
        assert!(result.is_ok());

        let (vertices, indices) = result.unwrap();
        assert!(!vertices.is_empty());
        assert!(!indices.is_empty());
    }

    #[test]
    fn test_generate_unknown_shape() {
        let params = BTreeMap::new();
        let result =
            InterferenceChecker::generate_mesh_from_parameters_static("unknown_shape", &params);
        assert!(result.is_err());
    }

    #[test]
    fn test_interference_type() {
        let interference = Interference {
            component1: ComponentId::new(1),
            component2: ComponentId::new(2),
            interference_type: InterferenceType::Interference,
            volume: 10.0,
            max_penetration: 2.0,
            triangle_pair_count: 3,
        };

        assert_eq!(interference.component1, ComponentId::new(1));
        assert_eq!(interference.component2, ComponentId::new(2));
        assert_eq!(interference.volume, 10.0);
        assert_eq!(interference.max_penetration, 2.0);
        assert_eq!(interference.triangle_pair_count, 3);
    }

    #[test]
    fn test_clearance_result() {
        let clearance = ClearanceResult {
            component1: ComponentId::new(1),
            component2: ComponentId::new(2),
            min_clearance: 5.0,
        };

        assert_eq!(clearance.component1, ComponentId::new(1));
        assert_eq!(clearance.component2, ComponentId::new(2));
        assert_eq!(clearance.min_clearance, 5.0);
    }
