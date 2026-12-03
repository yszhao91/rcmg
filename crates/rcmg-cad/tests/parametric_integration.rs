//! 参数化建模端到端测试
//!
//! 展示完整的参数化建模工作流。

use rcmg_cad::{Document, DocumentId, Expression, ExtrudeFeature, RevolveFeature};
use rcmg_core::XYZ;

#[test]
fn test_parametric_box_workflow() {
    // 创建文档
    let mut doc = Document::new(DocumentId(1), "Parametric Box".into());

    // 添加参数
    let _width_param = doc.parameters.add_float("width".into(), 10.0);
    let height_param = doc.parameters.add_float("height".into(), 5.0);

    // 创建矩形轮廓
    let profile = vec![
        XYZ::new(-5.0, -5.0, 0.0),
        XYZ::new(5.0, -5.0, 0.0),
        XYZ::new(5.0, 5.0, 0.0),
        XYZ::new(-5.0, 5.0, 0.0),
    ];

    // 创建拉伸特征（使用参数驱动）
    let extrude = ExtrudeFeature::with_parameter("Box Extrude".into(), profile, height_param);

    // 添加特征到文档
    let feature_id = doc.add_feature(Box::new(extrude));

    // 验证特征已添加
    assert_eq!(doc.feature_count(), 1);
    assert_eq!(doc.parameter_count(), 2);

    // 重新计算所有特征
    assert!(doc.recompute().is_ok());

    // 验证特征状态
    let node = doc.feature_tree.get_node(feature_id).unwrap();
    assert_eq!(node.state, rcmg_cad::FeatureState::Valid);
    assert!(node.result.is_some());

    // 修改参数
    doc.parameters
        .set_value(height_param, rcmg_cad::ParameterValue::Float(8.0));

    // 标记特征为无效（参数改变）
    doc.feature_tree.invalidate_feature(feature_id);

    // 重新计算
    assert!(doc.recompute().is_ok());

    // 验证特征重新计算成功
    let node = doc.feature_tree.get_node(feature_id).unwrap();
    assert_eq!(node.state, rcmg_cad::FeatureState::Valid);
}

#[test]
fn test_parametric_expression_driven() {
    let mut doc = Document::new(DocumentId(2), "Expression Test".into());

    // 添加基础参数
    let radius_param = doc.parameters.add_float("radius".into(), 5.0);
    let multiplier_param = doc.parameters.add_float("multiplier".into(), 2.0);

    // 创建表达式：height = radius * multiplier
    let height_expr = Expression::multiply(
        Expression::parameter(radius_param),
        Expression::parameter(multiplier_param),
    );

    // 创建圆形轮廓
    let mut profile = Vec::new();
    let segments = 16;
    for i in 0..segments {
        let angle = 2.0 * core::f32::consts::PI * i as f32 / segments as f32;
        profile.push(XYZ::new(5.0 * angle.cos(), 5.0 * angle.sin(), 0.0));
    }

    // 创建表达式驱动的拉伸特征
    let extrude = ExtrudeFeature::with_expression("Cylinder".into(), profile, height_expr);

    let feature_id = doc.add_feature(Box::new(extrude));

    // 重新计算
    assert!(doc.recompute().is_ok());

    // 验证特征状态
    let node = doc.feature_tree.get_node(feature_id).unwrap();
    assert_eq!(node.state, rcmg_cad::FeatureState::Valid);
}

#[test]
fn test_feature_suppression() {
    let mut doc = Document::new(DocumentId(3), "Suppression Test".into());

    // 创建简单轮廓
    let profile = vec![
        XYZ::new(-1.0, -1.0, 0.0),
        XYZ::new(1.0, -1.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(-1.0, 1.0, 0.0),
    ];

    let extrude = ExtrudeFeature::new("Box".into(), profile, 2.0);
    let feature_id = doc.add_feature(Box::new(extrude));

    // 重新计算
    assert!(doc.recompute().is_ok());
    let node = doc.feature_tree.get_node(feature_id).unwrap();
    assert_eq!(node.state, rcmg_cad::FeatureState::Valid);

    // 抑制特征
    doc.suppress_feature(feature_id);
    let node = doc.feature_tree.get_node(feature_id).unwrap();
    assert_eq!(node.state, rcmg_cad::FeatureState::Suppressed);

    // 取消抑制
    doc.unsuppress_feature(feature_id);
    let node = doc.feature_tree.get_node(feature_id).unwrap();
    assert_eq!(node.state, rcmg_cad::FeatureState::Invalid);

    // 重新计算
    assert!(doc.recompute().is_ok());
    let node = doc.feature_tree.get_node(feature_id).unwrap();
    assert_eq!(node.state, rcmg_cad::FeatureState::Valid);
}

#[test]
fn test_multiple_features() {
    let mut doc = Document::new(DocumentId(4), "Multiple Features".into());

    // 创建第一个特征
    let profile1 = vec![
        XYZ::new(-2.0, -2.0, 0.0),
        XYZ::new(2.0, -2.0, 0.0),
        XYZ::new(2.0, 2.0, 0.0),
        XYZ::new(-2.0, 2.0, 0.0),
    ];
    let extrude1 = ExtrudeFeature::new("Base".into(), profile1, 3.0);
    let _id1 = doc.add_feature(Box::new(extrude1));

    // 创建第二个特征
    let profile2 = vec![XYZ::new(1.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 2.0)];
    let revolve = RevolveFeature::new(
        "Cylinder".into(),
        profile2,
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0),
        core::f32::consts::PI * 2.0,
    );
    let _id2 = doc.add_feature(Box::new(revolve));

    // 验证特征数量
    assert_eq!(doc.feature_count(), 2);

    // 重新计算所有特征
    assert!(doc.recompute().is_ok());

    // 验证所有特征都有效
    for feature_id in doc.feature_tree.all_features() {
        let node = doc.feature_tree.get_node(feature_id).unwrap();
        assert_eq!(node.state, rcmg_cad::FeatureState::Valid);
    }
}

#[test]
fn test_feature_removal() {
    let mut doc = Document::new(DocumentId(5), "Removal Test".into());

    // 添加特征
    let profile = vec![
        XYZ::new(-1.0, -1.0, 0.0),
        XYZ::new(1.0, -1.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(-1.0, 1.0, 0.0),
    ];
    let extrude = ExtrudeFeature::new("Box".into(), profile, 2.0);
    let feature_id = doc.add_feature(Box::new(extrude));

    assert_eq!(doc.feature_count(), 1);

    // 删除特征
    assert!(doc.remove_feature(feature_id));
    assert_eq!(doc.feature_count(), 0);

    // 尝试删除不存在的特征
    assert!(!doc.remove_feature(feature_id));
}

#[test]
fn test_complex_expression() {
    let mut doc = Document::new(DocumentId(6), "Complex Expression".into());

    // 添加参数
    let x = doc.parameters.add_float("x".into(), 3.0);
    let y = doc.parameters.add_float("y".into(), 4.0);

    // 创建复杂表达式：sqrt(x^2 + y^2)
    let expr = Expression::Sqrt(Box::new(Expression::add(
        Expression::Power(
            Box::new(Expression::parameter(x)),
            Box::new(Expression::constant(2.0)),
        ),
        Expression::Power(
            Box::new(Expression::parameter(y)),
            Box::new(Expression::constant(2.0)),
        ),
    )));

    // 求值
    let result = expr.evaluate(&doc.parameters).unwrap();
    assert!((result - 5.0).abs() < 1e-6);

    // 创建使用该表达式的特征
    let profile = vec![
        XYZ::new(-1.0, -1.0, 0.0),
        XYZ::new(1.0, -1.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(-1.0, 1.0, 0.0),
    ];
    let extrude = ExtrudeFeature::with_expression("Box".into(), profile, expr);
    let feature_id = doc.add_feature(Box::new(extrude));

    // 重新计算
    assert!(doc.recompute().is_ok());
    let node = doc.feature_tree.get_node(feature_id).unwrap();
    assert_eq!(node.state, rcmg_cad::FeatureState::Valid);
}
