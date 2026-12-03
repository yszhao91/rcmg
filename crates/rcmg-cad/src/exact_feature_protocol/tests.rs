use alloc::{boxed::Box, vec::Vec};

use rcmg_core::XYZ;

use super::*;
use crate::exact_primitives::{
    ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions,
};
use crate::{ExactBlendContinuity, ExactFilletCornerMode, ExactFilletDefinition, ExactRadiusLaw};

const TOLERANCE: f32 = 1.0e-5;

struct OpenShellKernel;

impl ExactFeatureKernel for OpenShellKernel {
    fn kind(&self) -> ExactFeatureKind {
        ExactFeatureKind::Fillet
    }

    fn capabilities(&self) -> ExactFeatureCapabilities {
        ExactFeatureCapabilities {
            variable_law: false,
            curvature_continuity: false,
            tangent_propagation: false,
            multi_selection: false,
        }
    }

    fn validation_tolerance(&self) -> f32 {
        TOLERANCE
    }

    fn execute(
        &self,
        input: &BRepTopology,
        _definition: &ExactFeatureDefinition,
    ) -> Result<ExactFeatureKernelResult, ExactFeatureError> {
        let mut topology = input.clone();
        topology.shells[topology.solids[0].outer_shell.0].closed = false;
        Ok(ExactFeatureKernelResult {
            topology,
            modified: Vec::new(),
            generated: Vec::new(),
            deleted: Vec::new(),
            diagnostics: Vec::new(),
            audit: None,
        })
    }
}

fn cuboid() -> BRepTopology {
    let frame = ExactPrimitiveFrame::from_xy(
        XYZ::ZERO,
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )
    .expect("测试标架应有效");
    ExactPrimitiveFactory::cuboid(
        frame,
        [10.0, 8.0, 6.0],
        ExactPrimitiveOptions::default(),
    )
    .expect("测试长方体应构造成功")
}

#[test]
fn registry_rejects_open_shell_result_without_mutating_input() {
    let input = cuboid();
    let input_shell = input.solids[0].outer_shell;
    let edge = ExactSubshapeReference::edge(&input, input.edges[0].id, TOLERANCE)
        .expect("测试边应可稳定引用");
    let definition = ExactFeatureDefinition::Fillet(ExactFilletDefinition {
        edges: alloc::vec![edge],
        radius: ExactRadiusLaw::Constant(1.0),
        continuity: ExactBlendContinuity::TangentG1,
        corner_mode: ExactFilletCornerMode::RollingBall,
        tangent_propagation: false,
    });
    let mut registry = ExactFeatureRegistry::new();
    registry
        .register(Box::new(OpenShellKernel))
        .expect("测试内核应注册成功");

    let error = registry
        .execute(&input, &definition)
        .expect_err("开壳结果必须被实体审计门拒绝");

    assert!(matches!(error, ExactFeatureError::InvalidResultSolid { .. }));
    assert!(input.shells[input_shell.0].closed, "失败事务不得修改调用方输入");
}
