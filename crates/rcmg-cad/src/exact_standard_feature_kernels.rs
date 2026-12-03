//! RCMG 标准精确实体特征内核的统一装配入口。

use crate::{
    ExactFeatureError, ExactFeatureRegistry, register_exact_convex_chamfer_kernel,
    register_exact_convex_draft_kernel, register_exact_convex_shell_kernel,
    register_exact_prismatic_fillet_kernel,
};

/// 创建安装了当前标准圆角、倒角、抽壳和拔模实现的精确特征注册表。
pub fn standard_exact_feature_registry(
    tolerance: f32,
) -> Result<ExactFeatureRegistry, ExactFeatureError> {
    let mut registry = ExactFeatureRegistry::new();
    register_standard_exact_feature_kernels(&mut registry, tolerance)?;
    Ok(registry)
}

/// 将当前标准精确实体特征内核安装到调用方提供的注册表。
pub fn register_standard_exact_feature_kernels(
    registry: &mut ExactFeatureRegistry,
    tolerance: f32,
) -> Result<(), ExactFeatureError> {
    register_exact_prismatic_fillet_kernel(registry, tolerance)?;
    register_exact_convex_chamfer_kernel(registry, tolerance)?;
    register_exact_convex_shell_kernel(registry, tolerance)?;
    register_exact_convex_draft_kernel(registry, tolerance)
}
