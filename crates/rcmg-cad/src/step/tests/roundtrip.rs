//! STEP 确定性往返测试。

use super::*;

#[test]
fn test_step_roundtrip() {
    // 创建包含多种实体类型的 STEP 文件
    let original_step = r#"
DATA;
#1 = CARTESIAN_POINT('origin', (0.0, 0.0, 0.0));
#2 = DIRECTION('z_axis', (0.0, 0.0, 1.0));
#3 = DIRECTION('x_axis', (1.0, 0.0, 0.0));
#4 = AXIS2_PLACEMENT_3D('placement', #1, #2, #3);
#5 = PLANE('base_plane', #4);
#6 = CARTESIAN_POINT('cp0', (0.0, 0.0, 0.0));
#7 = CARTESIAN_POINT('cp1', (1.0, 0.0, 0.0));
#8 = CARTESIAN_POINT('cp2', (2.0, 1.0, 0.0));
#9 = B_SPLINE_CURVE_WITH_KNOTS('curve1', 2, (#6, #7, #8), .UNSPECIFIED., .F., .F., (3, 3), (0.0, 1.0), .UNSPECIFIED.);
ENDSEC;
"#;

    // 第一次解析
    let file1 = StepFile::parse(original_step).unwrap();
    assert_eq!(file1.entities.len(), 9);

    // 导出
    let exported = file1.export();

    // 第二次解析导出的内容
    let file2 = StepFile::parse(&exported).unwrap();
    assert_eq!(file2.entities.len(), 9);

    // 验证关键实体保持一致
    match file2.get_entity(5).unwrap() {
        StepEntity::Plane { name, position } => {
            assert_eq!(name, "base_plane");
            assert_eq!(*position, 4);
        }
        _ => panic!("Expected Plane entity"),
    }

    match file2.get_entity(9).unwrap() {
        StepEntity::BSplineCurve {
            name,
            degree,
            control_points,
            ..
        } => {
            assert_eq!(name, "curve1");
            assert_eq!(*degree, 2);
            assert_eq!(control_points.len(), 3);
        }
        _ => panic!("Expected BSplineCurve entity"),
    }
}
