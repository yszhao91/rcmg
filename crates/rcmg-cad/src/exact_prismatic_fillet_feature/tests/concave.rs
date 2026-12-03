use super::*;

fn rectangular_relief() -> ExactProfileLoop {
    ExactProfileLoop {
        source_name: "relief".into(),
        // 内环按顺时针方向声明，材料位于轮廓右侧。
        edges: vec![
            reversed_profile_line("relief_top", [10.0, 4.0], [-10.0, 4.0]),
            reversed_profile_line("relief_right", [10.0, -4.0], [10.0, 4.0]),
            reversed_profile_line("relief_bottom", [-10.0, -4.0], [10.0, -4.0]),
            reversed_profile_line("relief_left", [-10.0, 4.0], [-10.0, -4.0]),
        ],
    }
}

#[test]
fn rectangular_inner_vertical_edges_support_concave_fillet() {
    let outer = ExactProfileLoop {
        source_name: "outer".into(),
        edges: vec![
            reversed_profile_line("outer_top", [-40.0, 25.0], [40.0, 25.0]),
            reversed_profile_line("outer_left", [-40.0, -25.0], [-40.0, 25.0]),
            reversed_profile_line("outer_bottom", [40.0, -25.0], [-40.0, -25.0]),
            reversed_profile_line("outer_right", [40.0, 25.0], [40.0, -25.0]),
        ],
    };
    let extrusion = extrude_exact_regions(
        &[ExactProfileRegion {
            source_name: "plate".into(),
            outer,
            holes: vec![rectangular_relief()],
        }],
        XYZ::ZERO,
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 6.0),
        TOLERANCE,
    )
    .expect("带矩形减重窗的板件应可精确拉伸");
    let selected = extrusion
        .edges
        .iter()
        .filter(|edge| edge.source_name.starts_with("relief_"))
        .map(|edge| {
            ExactSubshapeReference::edge(
                &extrusion.topology,
                edge.vertical_start_edge.expect("Line轮廓必须生成真实纵边"),
                TOLERANCE,
            )
            .expect("减重窗纵向内棱应可稳定引用")
        })
        .collect::<Vec<_>>();
    assert_eq!(selected.len(), 4);

    let result = ExactPrismaticFilletKernel::new(TOLERANCE)
        .expect("圆角内核应创建成功")
        .execute(
            &extrusion.topology,
            &ExactFeatureDefinition::Fillet(ExactFilletDefinition {
                edges: selected,
                radius: ExactRadiusLaw::Constant(1.0),
                continuity: ExactBlendContinuity::TangentG1,
                corner_mode: ExactFilletCornerMode::RollingBall,
                tangent_propagation: false,
            }),
        )
        .expect("矩形减重窗四条凹棱应共享同一圆角特征");

    result.topology.validate().expect("凹棱圆角结果应保持有效");
    let generated_faces = result
        .generated
        .iter()
        .filter(|reference| {
            matches!(
                reference.resolve(&result.topology),
                Ok(ExactResolvedSubshape::Face(_))
            )
        })
        .count();
    assert_eq!(generated_faces, 4);
    tessellate_brep(
        &result.topology,
        TessellationOptions {
            chord_tolerance: 0.02,
            max_curve_depth: 12,
        },
    )
    .expect("凹棱圆角结果应可完整网格化");
}
